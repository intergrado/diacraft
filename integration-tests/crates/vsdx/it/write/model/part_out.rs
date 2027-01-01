//! **A page or master part is written shape by shape**, and says byte for byte what its tree says: one shape becomes an element, is written, and is let go of before the next is made. What is held
//! beside the model and the text of the part is one shape's tree, **counted** by this binary's allocator in a child process (`GLOBAL` in `main.rs`), and a part that a read would refuse is refused at
//! the shape that passes the cap.
//!
//! The other way to make a part, one tree of all of it, is the tests' own (`diacraft_vsdx::work::from_trees`). Every model that the tests of this folder write is written both ways
//! ([`both_ways`]).

use std::cell::Cell;
#[cfg(target_os = "linux")]
use std::process::Command;
use std::sync::Arc;

use diacraft_container::xml::{self, El, Node};
use diacraft_doc::{Document, ForeignData, Media, Passthrough, Placed, RawAttrs, RawNode, Shape, ShapeList, ShapeType, VsdxHeld};
use diacraft_testkit::package::{DIR, NS_2012, NS_R, OD, PageSpec, Pkg, VsdxBuilder, cell, shape, typical_shape};
use diacraft_vsdx::test_support::caps::{with_part_items, with_tree_items};
use diacraft_vsdx::{Limits, OriginalBytes, WriteError, WriteOptions, Written, largest_part, read_partial, work, write_with};

use super::model_writer::{PAGE1, options, parts, text_of};
use crate::read_ok;

/// How a child makes the part: `shapes`, or `tree`.
const WAY: &str = "DIACRAFT_VSDX_PART_WAY";

/// The bytes that a save may hold beside the model and the text of a page part while it makes it.
#[cfg(target_os = "linux")]
const BESIDE: usize = 8 << 20;

thread_local! {
    /// The pieces of page and master parts that saves on this thread made while [`pieces_of`] looked on.
    static PIECES: Cell<usize> = const { Cell::new(0) };
    /// The bytes in use beside the text of the part when the first piece was made, and the most since.
    static IN_USE: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}

/// The model `doc` written with no original, **and written again with each page and master part made from one tree of it**: the same bytes, or the same refusal.
pub(crate) fn both_ways(doc: &Document, opts: &WriteOptions) -> Result<Written, WriteError> {
    let made = write_with(doc, None, opts);
    match (&made, work::from_trees(|| write_with(doc, None, opts))) {
        (Ok(made), Ok(of_trees)) => {
            if made.bytes != of_trees.bytes {
                let (made, of_trees) = (parts(&made.bytes), parts(&of_trees.bytes));
                let other =
                    made.iter().find(|(name, bytes)| of_trees.get(*name) != Some(*bytes)).map(|(name, bytes)| (name, String::from_utf8_lossy(bytes)));
                panic!("a part is not that of its tree: {other:?}");
            }
        }
        (Err(made), Err(of_trees)) => assert_eq!(made.to_string(), of_trees.to_string(), "another refusal"),
        (Ok(_), Err(refused)) => panic!("written shape by shape, and refused from its trees: {refused}"),
        (Err(refused), Ok(_)) => panic!("written from its trees, and refused shape by shape: {refused}"),
    }
    made
}

/// What `save` gives, and the pieces of page and master parts that were made for it: a shape at the top of a page is one, and so is a kept node beside it.
fn pieces_of<T>(save: impl FnOnce() -> T) -> (T, usize) {
    PIECES.set(0);
    let given = work::watching_parts(|_| PIECES.set(PIECES.get() + 1), save);
    (given, PIECES.get())
}

/// The items of `el` and everything in it, as a read of a part counts them.
fn items(el: &El) -> u64 {
    let within = |node: &Node| if let Node::El(inner) = node { items(inner) } else { 1 };
    1 + el.attrs.len() as u64 + el.children.iter().map(within).sum::<u64>()
}

/// The items and the bytes of the largest page or master part of the package `bytes`.
fn largest_of(bytes: &[u8]) -> (u64, u64) {
    let starts = [format!("{DIR}/pages/page"), format!("{DIR}/masters/master")];
    let is_content = |name: &str| starts.iter().any(|start| name.starts_with(start.as_str())) && !name.ends_with("s.xml");
    let sizes =
        parts(bytes).into_iter().filter(|(name, _)| is_content(name)).map(|(_, part)| (items(&xml::parse(&part).unwrap()), part.len() as u64));
    sizes.fold((0, 0), |most, size| (most.0.max(size.0), most.1.max(size.1)))
}

/// A page part of its own, whose root holds `inside`, and the picture `rId1` beside it.
fn page_part(inside: &str) -> Vec<u8> {
    let part = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><PageContents xmlns="{NS_2012}" xmlns:r="{NS_R}" xmlns:x="urn:x" x:root="kept">{inside}</PageContents>"#
    );
    VsdxBuilder::new()
        .page(PageSpec::new(1, "P").part(&part).rel("rId1", &format!("{OD}image"), "../media/image1.png"))
        .with(Pkg::new().part_without_override(&format!("{DIR}/media/image1.png"), b"\x89PNG.fake").default_type("png", "image/png"))
        .build()
}

/// The page of `doc` as the page of a drawing made new, which has no part yet.
fn in_a_new_drawing(doc: &Document) -> Document {
    let mut new = Document::new_blank();
    let mut page = diacraft_doc::Page::clone(doc.pages.get(0).unwrap());
    (page.part_name, page.rel_id) = (None, None);
    new.pages = std::iter::once(Arc::new(page)).collect();
    new
}

/// The model of a file of one page: `n` shapes that are `shape` but for their `ID`s, and hold one sheet.
fn page_of(n: u32, shape: &str) -> Document {
    let (mut doc, _) = read_ok(&VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(shape)).build());
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::clone(page.shapes.get(0).unwrap());
    page.shapes = (1..=n).map(|id| Arc::new(Shape { id, ..Shape::clone(&shape) })).collect();
    doc
}

#[test]
fn whatever_a_page_part_holds_beside_its_shapes_its_text_is_that_of_its_tree() {
    let picture = |id: u32| format!(r#"<Shape ID="{id}" Type="Foreign"><ForeignData ForeignType="Bitmap"><Rel r:id="rId1"/></ForeignData></Shape>"#);
    let marker = r#"<Shape ID="4294967295" MasterShape="7" Del="1"/>"#;
    let cases = [
        (
            "comments and elements kept between the shapes",
            r#"<!--a--><Shapes x:list="1"><!--b--><Shape ID="1"/><!--c--><Shape ID="2"/><x:n>t</x:n></Shapes><?pi d?>"#.to_owned(),
            "<!--c-->",
        ),
        ("no shape, and nodes kept in the list", r#"<Shapes><!--alone--><x:n/></Shapes>"#.to_owned(), "<!--alone-->"),
        ("no list, and a node kept in the root", "<!--only-->".to_owned(), "<!--only-->"),
        (
            "connects alone",
            r#"<Connects><!--k--><Connect FromSheet="1" FromCell="BeginX" FromPart="9" ToSheet="2" ToCell="PinX" ToPart="3" x:a="1"/></Connects>"#
                .to_owned(),
            "<Connect ",
        ),
        (
            "pictures in groups",
            format!(
                r#"<Shapes><Shape ID="1" Type="Group"><Shapes><!--in-->{}<Shape ID="3" Type="Group"><Shapes>{}</Shapes></Shape></Shapes></Shape></Shapes>"#,
                picture(2),
                picture(4)
            ),
            "<!--in-->",
        ),
        (
            "markers of deleted members",
            format!(r#"<Shapes><Shape ID="1" Type="Group"><Shapes>{marker}<Shape ID="2"/>{marker}</Shapes></Shape><Shape ID="3"/></Shapes>"#),
            r#"Del="1""#,
        ),
    ];
    for (what, inside, holds) in cases {
        let (doc, _) = read_ok(&page_part(&inside));
        for (doc, how) in [(in_a_new_drawing(&doc), "in a new drawing"), (doc, "from the model of a file")] {
            let (written, pieces) = pieces_of(|| write_with(&doc, None, &options(true)));
            let written = written.unwrap_or_else(|e| panic!("{what}, {how}: {e}"));
            assert!(pieces > 0, "{what}, {how}: no piece of the page was made on its own");
            assert!(text_of(&written.bytes, PAGE1).contains(holds), "{what}, {how}: {}", text_of(&written.bytes, PAGE1));
            both_ways(&doc, &options(true)).unwrap();
            let (said, (items, bytes)) = (largest_part(&doc, Some(true)).unwrap(), largest_of(&written.bytes));
            assert_eq!(said.0, items, "{what}, {how}: the items");
            assert!(said.1 >= bytes, "{what}, {how}: {} bytes said, and the part has {bytes}", said.1);
        }
    }
}

#[test]
fn a_picture_that_names_no_relationship_is_given_one_in_a_group_too_and_is_counted_with_it() {
    let media = Arc::new(Media {
        part: Arc::from(format!("{DIR}/media/one.png")),
        content_type: Arc::from("image/png"),
        bytes: Arc::from(&b"\x89PNG\x01"[..]),
    });
    let foreign = ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(media), ..ForeignData::default() };
    let picture = |id: u32| Arc::new(Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign.clone())), ..Shape::new(id) });
    let group = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(vec![Arc::new(Shape::new(2)), picture(3)]), ..Shape::new(1) };
    for held in [None, Some(Arc::new(VsdxHeld::default()))] {
        let mut doc = Document::new_blank();
        doc.vsdx = held;
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(vec![Arc::new(group.clone()), picture(4)]);
        let written = both_ways(&doc, &options(false)).unwrap();
        let text = text_of(&written.bytes, PAGE1);
        assert_eq!(text.matches("<Rel ").count(), 2, "{text}");
        let (said, (items, bytes)) = (largest_part(&doc, Some(false)).unwrap(), largest_of(&written.bytes));
        assert_eq!(said.0, items, "{text}");
        assert!(said.1 >= bytes, "{} bytes said, and the part has {bytes}", said.1);
    }
}

#[test]
fn a_shape_that_cannot_be_written_ends_the_save_at_that_shape_in_the_words_of_the_whole_part() {
    let mut doc = page_of(1_000, &typical_shape(1));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let comment = Placed { after: 0, node: RawNode::Comment(Arc::from("no -- comment")) };
    Arc::make_mut(page.shapes.get_mut(499).unwrap()).passthrough = Passthrough::from_nodes(vec![comment]);
    let (refused, pieces) = pieces_of(|| write_with(&doc, None, &options(false)));
    let refused = refused.expect_err("a comment that XML cannot hold");
    assert!(matches!(&refused, WriteError::Xml { part, .. } if part == PAGE1), "{refused}");
    assert_eq!(refused.class(), "xml_not_writable");
    assert_eq!(pieces, 500, "no shape after the one that is refused is made");
    let of_trees = work::from_trees(|| write_with(&doc, None, &options(false))).expect_err("a comment that XML cannot hold");
    assert_eq!(refused.to_string(), of_trees.to_string());
}

#[test]
fn a_page_of_one_item_more_than_a_read_takes_is_refused_at_the_shape_that_passes_it_and_the_question_before_a_save_says_the_same() {
    // Words with no mark are given none, and no row: a save that a page is too small for has nothing to leave out.
    let doc = page_of(1_000, &typical_shape(1).replace(r#"<cp IX="0"/>"#, ""));
    let save = || pieces_of(|| write_with(&doc, None, &options(false)));
    let (items, _) = largest_part(&doc, Some(false)).expect("a page that a file takes");
    let (written, pieces) = save();
    assert_eq!(pieces, 1_000);
    let file = written.unwrap().bytes;
    let (_, report) = read_ok(&file);
    assert_eq!(report.stats.max_xml_items as u64, items, "what the question says is what a read counts");

    let most = usize::try_from(items).unwrap();
    assert_eq!(with_part_items(most, || largest_part(&doc, Some(false))).map(|(items, _)| items), Some(items));
    with_part_items(most, save).0.expect("a page of as many items as a read takes");
    assert_eq!(with_part_items(most - 1, || largest_part(&doc, Some(false))), None);
    for (cap, made) in [(most - 1, 999..=999), (most / 2, 498..=500)] {
        let (refused, pieces) = with_part_items(cap, save);
        let refused = refused.expect_err("a page of more items than a read takes");
        assert!(
            matches!(refused, WriteError::Limit(what) if what.contains("more items in one page or master part than a read of the file takes")),
            "{refused}"
        );
        assert!(made.contains(&pieces), "{pieces} shapes were written before the one that passes {cap} items");
    }

    // The open of the file says the same number.
    let open = |most: usize| work::streaming_from(0, || read_partial(&file, &Limits { max_part_items: most, ..Limits::default() })).0;
    assert!(open(most).is_ok(), "a page of as many items as a part may have");
    let refused = open(most - 1).expect_err("a page of one item more");
    assert_eq!(refused.class(), "xml_too_complex");
    assert!(refused.to_string().contains(&format!("more than {} items", most - 1)), "{refused}");
}

#[test]
fn a_shape_of_more_items_than_one_tree_may_have_is_refused_in_words_wherever_it_is_made_and_the_shapes_beside_it_do_not_count() {
    let doc = page_of(100, &typical_shape(1));
    let (all, _) = largest_part(&doc, Some(false)).expect("a page that a file takes");
    let one = usize::try_from(all).unwrap() / 100;
    let words = "more items in one shape of a page or master part than a read of the file takes";
    let in_words = |refused: &WriteError| matches!(refused, WriteError::Limit(what) if what.contains(words));
    let save = || pieces_of(|| write_with(&doc, None, &options(false)));

    // A page that is made from the model: a hundred shapes, each within what one tree may have and all of them far past it.
    let (written, pieces) = with_tree_items(one + 1, save);
    assert_eq!(pieces, 100);
    assert_eq!(with_tree_items(one + 1, || largest_part(&doc, Some(false))).map(|(items, _)| items), Some(all));
    let (refused, pieces) = with_tree_items(one / 2, save);
    let refused = refused.expect_err("a shape of more items than a tree may have");
    assert!(in_words(&refused), "{refused}");
    assert_eq!((pieces, with_tree_items(one / 2, || largest_part(&doc, Some(false)))), (0, None), "the first shape is refused");

    // A page of a file that is written into: the members that a shape gains are held to the room of one tree with what the shape has.
    let file = written.unwrap().bytes;
    let (base, _) = read_ok(&file);
    let mut grown = base.clone();
    let page = Arc::make_mut(grown.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(49).unwrap());
    group.kind = ShapeType::Group;
    let member = Shape::clone(doc.pages.get(0).unwrap().shapes.get(0).unwrap());
    group.children = (0..5).map(|n| Arc::new(Shape { id: 101 + n, ..member.clone() })).collect();
    let save = || write_with(&grown, Some(&OriginalBytes { bytes: &file, baseline: Some(&base) }), &options(false));
    let refused = with_tree_items(5 * one, save).expect_err("the shape that grew has more items than a tree may have");
    assert!(in_words(&refused), "{refused}");
    let saved = with_tree_items(7 * one, save).expect("the shape that grew is within what a tree may have").bytes;
    assert_eq!(text_of(&saved, PAGE1).matches("<Shape ").count(), 105);
}

// ------------------------------------------------------------------------------------------------------------------- what a save holds

/// Notes the bytes in use beside the `held` bytes that the text of the part has taken.
fn note_in_use(held: usize) {
    let stats = crate::GLOBAL.stats();
    let now = stats.bytes_allocated.saturating_sub(stats.bytes_deallocated).saturating_sub(held);
    let (first, most) = IN_USE.get().unwrap_or((now, now));
    IN_USE.set(Some((first, most.max(now))));
}

#[test]
#[ignore = "run by the test below in a process of its own; alone it needs a way in the environment"]
fn child() {
    let way = std::env::var(WAY).expect("the way");
    let cells = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| cell(name, "1")).concat();
    let doc = page_of(20_000, &shape(1, &cells));
    let save = || work::watching_parts(note_in_use, || write_with(&doc, None, &options(false)));
    let written = if way == "tree" { work::from_trees(save) } else { save() };
    let bytes = written.unwrap().bytes.len();
    let (first, most) = IN_USE.get().expect("a page part was made");
    println!("\nHELD {} of a file of {bytes} bytes", most - first);
}

/// The most bytes in use beside the model and the text of a page part of 20,000 shapes while a child makes it `way`, over those in use when it starts.
#[cfg(target_os = "linux")]
fn held(way: &str) -> usize {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "write::model::part_out::child", "--ignored", "--nocapture", "--test-threads=1"])
        .env(WAY, way)
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{way}: {text}");
    let held = text.lines().find_map(|line| line.strip_prefix("HELD ")).and_then(|line| line.split(' ').next()).and_then(|bytes| bytes.parse().ok());
    held.unwrap_or_else(|| panic!("{way}: {text}"))
}

#[test]
#[cfg(target_os = "linux")]
fn a_new_page_holds_one_shapes_tree() {
    let (shape_by_shape, tree) = (held("shapes"), held("tree"));
    eprintln!("[part] a page of 20,000 shapes: {shape_by_shape} bytes held shape by shape, {tree} as a tree");
    assert!(shape_by_shape < BESIDE, "{shape_by_shape} bytes are held beside the model and the text of the page");
    assert!(tree > BESIDE, "the count sees a tree of the whole page: {tree} bytes");
}
