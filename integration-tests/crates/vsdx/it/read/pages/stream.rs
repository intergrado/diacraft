//! A page or master part that is read shape by shape comes to what its tree comes to, and the read
//! holds one shape of it at a time.

use diacraft_doc::Document;
use diacraft_testkit::package::{
    CT_PAGE, CT_PAGES, MasterSpec, NS_2011, NS_2012, NS_R, OD, PageSpec, Pkg, VIS, VsdxBuilder, cell, shape, shape_with, typical_shape,
};
use diacraft_vsdx::{Limits, read_partial, work};

use crate::support::both_ways::{Outcome, from_trees, read_both_ways, refused_both_ways, shape_by_shape, without_the_trees};

/// Makes a read on this thread wait for the threads to parse the parts it asked them for, for as long as it is held.
struct WaitForTheWorkAhead;

impl WaitForTheWorkAhead {
    fn on() -> WaitForTheWorkAhead {
        work::wait_for_the_work_ahead(true);
        WaitForTheWorkAhead
    }
}

impl Drop for WaitForTheWorkAhead {
    fn drop(&mut self) {
        work::wait_for_the_work_ahead(false);
    }
}

/// The file of one page whose part is `part`.
fn file_of(part: &str) -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").part(part)).build()
}

/// A page part whose root holds `inside`.
fn part_of(inside: &str) -> String {
    let root = format!("PageContents xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\"");
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><{root}>{inside}</PageContents>")
}

/// A page part that holds a list of shapes, `shapes` in it.
fn list_of(shapes: &str) -> String {
    part_of(&format!("<Shapes>{shapes}</Shapes>"))
}

/// `text` in UTF-16 with a byte order mark, little endian or big.
fn utf16(text: &str, little: bool) -> Vec<u8> {
    let mark = '\u{FEFF}'.to_string();
    let units = mark.encode_utf16().chain(text.encode_utf16());
    units.flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect()
}

/// The file of one page whose part is these bytes.
fn file_of_bytes(part: &[u8]) -> Vec<u8> {
    let page = PageSpec::new(1, "P").part("<PageContents/>");
    let put = |name: &str, bytes: &mut Vec<u8>| {
        if name.ends_with("pages/page1.xml") {
            bytes.clear();
            bytes.extend_from_slice(part);
        }
    };
    VsdxBuilder::new().page(page).pkg().map_parts(put).build()
}

/// The `ID`s of the shapes on the first page, at the top.
fn ids(doc: &Document) -> Vec<u32> {
    doc.pages.get(0).expect("a page").shapes.iter().map(|shape| shape.id).collect()
}

/// Parts that hold what a page may hold beside its shapes, each with the shapes it has at the top.
fn parts() -> Vec<(&'static str, String, Vec<u32>)> {
    let (one, two) = (shape(1, &cell("PinX", "1")), shape(2, &cell("PinX", "2")));
    let connect = "<Connect FromSheet=\"1\" FromCell=\"BeginX\" ToSheet=\"2\" ToCell=\"PinX\" more=\"x\"><!--c--></Connect>";
    let mut parts = vec![
        ("no list", part_of(""), vec![]),
        ("a root written empty", format!("<PageContents xmlns=\"{NS_2012}\"/>"), vec![]),
        ("lists written empty", part_of("<Shapes/><Connects/>"), vec![]),
        ("lists with nothing in them", part_of("<Shapes a=\"1\"></Shapes><Connects b=\"2\"></Connects>"), vec![]),
        ("one shape", list_of(&one), vec![1]),
        ("two lists of shapes", format!("{}<!--between--><Shapes>{two}</Shapes></PageContents>", unclosed(&list_of(&one))), vec![1]),
        ("a list of another vocabulary, then ours", part_of(&format!("<Shapes xmlns=\"urn:z\">{one}</Shapes><Shapes>{two}</Shapes>")), vec![2]),
        ("the namespace of 2011", format!("<PageContents xmlns=\"{NS_2011}\"><Shapes>{one}</Shapes></PageContents>"), vec![1]),
        ("no namespace", format!("<PageContents><Shapes>{one}</Shapes></PageContents>"), vec![1]),
        ("a root of another name", format!("<Contents xmlns=\"{NS_2012}\"><Shapes>{one}</Shapes></Contents><!--after-->"), vec![]),
        ("a root of another vocabulary", format!("<PageContents xmlns=\"urn:z\"><Shapes>{one}{two}</Shapes></PageContents>"), vec![]),
    ];
    let between = "\n text &amp; more<![CDATA[<data>]]><?note here?> \n";
    let mixed = format!("\n <!--a--><Shapes>\n<!--b-->{one}{between}{two} <!--c-->\n</Shapes><!--d-->tail<?end?>");
    parts.push(("comments, text and instructions between the shapes", part_of(&mixed), vec![1, 2]));
    let foreign = "<y:z xmlns:y=\"urn:q\"><y:w a=\"1\"/>deep</y:z>";
    parts.push(("a foreign element between two shapes", part_of(&format!("<Shapes>{one}{foreign}{two}<Other/></Shapes>{foreign}")), vec![1, 2]));
    let connects = format!("<Connects x=\"1\"><!--a-->{connect}<Connect ToSheet=\"9\"/>{connect}</Connects>");
    let around = format!("{connects}<Shapes>{one}{two}</Shapes><Connects>{connect}</Connects>");
    parts.push(("connects before the shapes, and a second list of them", part_of(&around), vec![1, 2]));
    let ours = "<k:Shape ID=\"1\"><k:Cell N=\"PinX\" V=\"7\"/></k:Shape>";
    let bound = format!("<Shapes xmlns:k=\"{NS_2012}\" xmlns:z=\"urn:z\">{ours}<z:Shape ID=\"2\"/></Shapes>");
    parts.push(("a prefix that the list binds", part_of(&bound), vec![1]));
    let named = format!("<k:Shapes xmlns:k=\"{NS_2011}\"><k:Shape ID=\"1\"/><Shape ID=\"2\"/></k:Shapes>");
    parts.push(("a list named by a prefix of its own", part_of(&named), vec![1, 2]));
    let group = shape_with(3, " Type=\"Group\"", &format!("<Shapes a=\"1\">{one}<!--m-->{two}</Shapes><Shapes>{one}</Shapes>"));
    parts.push(("an ID twice, one in a group", list_of(&format!("{one}{two}{one}{group}<Shape/>")), vec![1, 2, 1, 3, 0]));
    let marker = "<Shape ID=\"4294967295\" Del=\"1\"/>";
    parts.push(("deleted members", list_of(&format!("{marker}{one}{marker}")), vec![u32::MAX, 1, u32::MAX]));
    let member = shape_with(2, " MasterShape=\"5\"", "");
    let lost = shape_with(1, " Master=\"77\" LineStyle=\"88\"", &format!("<Shapes>{member}</Shapes>"));
    parts.push(("a master and a style that are not there", list_of(&lost), vec![1]));
    let compatibility = "xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:MustUnderstand=\"q\"";
    let understood = format!("<PageContents xmlns=\"{NS_2012}\" {compatibility}><Shapes>{one}</Shapes></PageContents>");
    parts.push(("what must be understood", understood, vec![1]));
    parts
}

/// `part` without the end tag of its root.
fn unclosed(part: &str) -> &str {
    part.strip_suffix("</PageContents>").expect("a part of this file's")
}

#[test]
fn a_page_is_the_same_from_its_tree_and_shape_by_shape_whatever_stands_beside_its_shapes() {
    for (what, part, shapes) in parts() {
        let (doc, _) = read_both_ways(what, &file_of(&part), &Limits::default());
        assert_eq!(ids(&doc), shapes, "{what}");
    }
}

#[test]
fn a_page_in_utf_16_and_one_with_a_byte_order_mark_and_windows_line_ends_are_the_same_both_ways() {
    for (what, part, shapes) in parts() {
        let text = part.replacen("encoding=\"utf-8\"", "encoding=\"utf-16\"", 1).replace('\n', "\r\n");
        for (form, bytes) in [("little endian", utf16(&text, true)), ("big endian", utf16(&text, false))] {
            let (doc, _) = read_both_ways(&format!("{what}, {form}"), &file_of_bytes(&bytes), &Limits::default());
            assert_eq!(ids(&doc), shapes, "{what}, {form}");
        }
        let marked = format!("\u{FEFF}{}", part.replace('\n', "\r\n"));
        let (doc, _) = read_both_ways(&format!("{what}, with a mark"), &file_of(&marked), &Limits::default());
        assert_eq!(ids(&doc), shapes, "{what}, with a mark");
    }
}

/// A file of masters, of pages of their instances, of pictures that are there and are not, and of two pages that name one part.
fn a_drawing() -> Vec<u8> {
    let picture = |id: u32, rel: &str| {
        let shown = format!("<ForeignData ForeignType=\"Bitmap\"><Rel r:id=\"{rel}\"/></ForeignData>");
        shape_with(id, " Type=\"Foreign\"", &shown)
    };
    let members = format!("<Shapes>{}{}</Shapes>", shape(6, &cell("Width", "1")), shape(7, "<Text>words<cp IX=\"0\"/>and<!--c-->more</Text>"));
    let master = MasterSpec::new(4, "Group").shapes(&shape_with(5, " Type=\"Group\"", &members));
    let instance = |id: u32| {
        let own = format!("<Shapes>{}{}</Shapes>", shape_with(id + 1, " MasterShape=\"6\"", ""), shape_with(id + 2, " MasterShape=\"99\"", ""));
        shape_with(id, " Type=\"Group\" Master=\"4\"", &own)
    };
    let instances: String = (0..20).map(|i| instance(100 + 10 * i)).collect();
    let pictures = [picture(1, "rId1"), picture(2, "rId2"), picture(3, "rId9"), picture(4, "rId1")].concat();
    let image = format!("{OD}image");
    VsdxBuilder::new()
        .master(master)
        .master(MasterSpec::new(8, "Pair").shapes(&format!("{}<!--two-->{}", shape(1, ""), shape(2, ""))))
        .page(PageSpec::new(1, "Instances").shapes(&instances))
        .page(PageSpec::new(2, "Pictures").shapes(&pictures).rel("rId1", &image, "../media/image1.png").rel("rId2", &image, "../media/gone.png"))
        .page(PageSpec::new(3, "Typical").shapes(&(1..40).map(typical_shape).collect::<String>()))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", [0x89, b'P', b'N', b'G', 1, 2, 3]))
        .build()
}

#[test]
fn a_drawing_of_masters_instances_and_pictures_is_the_same_both_ways() {
    let (doc, report) = read_both_ways("a drawing", &a_drawing(), &Limits::default());
    assert_eq!((doc.masters.len(), doc.pages.len(), report.stats.shapes), (2, 3, 5 + 60 + 4 + 39));
    assert_eq!(report.warning_count("picture_unresolved"), 2, "a part that is not there and a relationship that is not there");
    assert_eq!(report.warning_count("master_shape_not_found"), 20);
}

#[test]
fn a_part_that_two_pages_name_is_read_once_and_charged_twice_both_ways() {
    let row = |id: u32| format!("<Page ID=\"{id}\" Name=\"P{id}\"><Rel r:id=\"rId1\"/></Page>");
    let pages = format!("<Pages xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\">{}{}</Pages>", row(1), row(2));
    let pkg = Pkg::new()
        .part("/visio/pages/pages.xml", CT_PAGES, pages)
        .rel("/visio/document.xml", "rId50", &format!("{VIS}pages"), "pages/pages.xml")
        .part("/visio/pages/page1.xml", CT_PAGE, list_of(&(1..5).map(typical_shape).collect::<String>()))
        .rel("/visio/pages/pages.xml", "rId1", &format!("{VIS}page"), "page1.xml");
    let bytes = VsdxBuilder::new().without_pages_part().with(pkg).build();
    let (doc, report) = read_both_ways("one part", &bytes, &Limits::default());
    assert!(doc.pages.get(0).unwrap().shapes.is_same_list_as(&doc.pages.get(1).unwrap().shapes));
    assert_eq!(report.stats.shapes, 8);
    assert_eq!(shape_by_shape(&bytes, &Limits::default()).1, 1, "the part is read once");
}

#[test]
fn a_part_that_is_no_xml_or_past_a_limit_of_xml_is_refused_in_the_same_words_both_ways() {
    let shapes: String = (1..=6).map(typical_shape).collect();
    let whole = list_of(&shapes);
    let cut = whole.split_at(whole.rfind("LineTo").expect("a row of the last shape")).0.to_owned();
    let page = |inside: &str| part_of(&format!("<Shapes>{shapes}</Shapes>{inside}"));
    let deep = |n: usize| list_of(&format!("{shapes}<Shape ID=\"9\">{}{}</Shape>", "<a>".repeat(n), "</a>".repeat(n)));
    for (what, part, class) in [
        ("cut in the middle of a shape", cut, "xml_malformed"),
        ("a list that is never closed", part_of(&format!("<Shapes>{shapes}")), "xml_malformed"),
        ("a wrong end tag", part_of(&format!("<Shapes>{shapes}<Shape ID=\"9\"></Shapes></Shape>")), "xml_malformed"),
        ("an entity", page("<x>&bogus;</x>"), "xml_entity_refused"),
        ("a DTD", page("").replacen("<PageContents", "<!DOCTYPE x><PageContents", 1), "xml_entity_refused"),
        ("a second root", format!("{}<PageContents/>", page("")), "xml_malformed"),
        ("text after the root", format!("{}tail", page("")), "xml_malformed"),
        ("a character that XML does not allow", page("<x a=\"\u{1}\"/>"), "xml_malformed"),
        ("a declaration after the shapes", page("<?xml version=\"1.0\"?>"), "xml_malformed"),
        ("elements nested too deep", deep(198), "xml_too_complex"),
        ("a root of another name with a fault", format!("<Contents xmlns=\"{NS_2012}\"><Shapes>{shapes}</Contents>"), "xml_malformed"),
    ] {
        let error = refused_both_ways(what, &file_of(&part), &Limits::default());
        assert_eq!(error.class(), class, "{what}: {error}");
    }
    let _ = read_both_ways("elements nested as deep as may be", &file_of(&deep(197)), &Limits::default());
    let late = utf16(&page("<x>&bogus;</x>").replacen("utf-8", "utf-16", 1), true);
    assert_eq!(refused_both_ways("an entity in UTF-16", &file_of_bytes(&late), &Limits::default()).class(), "xml_entity_refused");
    let not_text = [page("").as_bytes(), &[0xFF, 0xFE, 0xFF]].concat();
    assert_eq!(refused_both_ways("bytes that are no text", &file_of_bytes(&not_text), &Limits::default()).class(), "xml_malformed");
}

#[test]
fn a_shape_past_the_items_a_tree_may_have_and_a_part_past_them_are_refused_as_too_complex_both_ways() {
    let mut limits = Limits { max_part_items: 1_000, ..Limits::default() };
    limits.opc.xml.max_nodes = 1_000;
    let too_many = "XML has more than 1000 items";
    let one = file_of(&list_of(&(shape(1, "") + &shape(2, &"<z/>".repeat(1_001)))));
    let many = file_of(&list_of(&(0..600).map(|id| shape(id, "")).collect::<String>()));
    let beside = file_of(&part_of(&format!("<Shapes/>{}", "<z/>".repeat(1_001))));
    for (what, bytes) in [("one shape", one), ("the shapes together", many), ("what stands beside them", beside)] {
        let error = refused_both_ways(what, &bytes, &limits);
        assert_eq!(error.class(), "xml_too_complex", "{what}");
        assert!(error.to_string().contains(too_many), "{what}: {error}");
    }
}

#[test]
fn a_part_read_shape_by_shape_may_have_more_items_than_a_tree_and_not_one_more_than_a_part_may() {
    let shapes: String = (0..600).map(|id| shape(id, "")).collect();
    let bytes = file_of(&list_of(&shapes));
    let items = shape_by_shape(&bytes, &Limits::default()).0.1.stats.max_xml_items;
    assert!(items > 1_200, "each shape is an element and its number: {items}");

    let mut limits = Limits { max_part_items: items, ..Limits::default() };
    limits.opc.xml.max_nodes = 1_000;
    let ((doc, _), parts) = shape_by_shape(&bytes, &limits);
    assert_eq!((doc.expect("no shape has more items than a tree").pages.get(0).unwrap().shapes.len(), parts), (600, 1));
    for most in [items - 1, 1_100, 900] {
        limits.max_part_items = most;
        let ((refused, _), _) = shape_by_shape(&bytes, &limits);
        let refused = refused.expect_err("a part of more items than a part may have");
        assert_eq!(refused.class(), "xml_too_complex", "{most}: {refused}");
        assert!(refused.to_string().contains(&format!("XML has more than {most} items")), "{most}: {refused}");
    }

    // One shape is one tree, whatever the part may have.
    let one = file_of(&list_of(&(shapes.clone() + &shape(600, &"<z/>".repeat(1_001)))));
    let ((refused, _), _) = shape_by_shape(&one, &Limits { max_part_items: 32_000_000, ..limits.clone() });
    let refused = refused.expect_err("a shape of more items than a tree may have");
    assert_eq!(refused.class(), "xml_too_complex", "{refused}");
    assert!(refused.to_string().contains("XML has more than 1000 items"), "{refused}");
}

#[test]
fn a_part_in_utf_16_has_no_more_items_than_a_tree_since_a_save_patches_it_as_one() {
    let shapes: String = (0..600).map(|id| shape(id, "")).collect();
    let bytes = file_of_bytes(&utf16(&list_of(&shapes).replacen("utf-8", "utf-16", 1), true));
    let mut limits = Limits::default();
    assert!(shape_by_shape(&bytes, &limits).0.0.is_ok());
    limits.opc.xml.max_nodes = 1_000;
    let error = refused_both_ways("a part in UTF-16", &bytes, &limits);
    assert_eq!(error.class(), "xml_too_complex", "{error}");
    assert!(error.to_string().contains("XML has more than 1000 items"), "{error}");
}

#[test]
fn the_caps_of_a_read_are_what_they_are() {
    // The figures, as literals and not as the constants they come from, so that a change of one of them is seen.
    let limits = Limits::default();
    assert_eq!((limits.max_part_items, limits.opc.xml.max_nodes), (32_000_000, 6_000_000), "the items of a part, and of one tree");
    assert_eq!((limits.max_items, limits.max_cells, limits.max_carry_steps), (48_000_000, 16_000_000, 48_000_000));
}

#[test]
fn a_cap_of_the_document_that_a_shape_passes_is_the_same_refusal_both_ways() {
    let bytes = a_drawing();
    for (what, limits, class) in [
        ("items", Limits { max_items: 900, ..Limits::default() }, "too_many_items"),
        ("cells", Limits { max_cells: 200, ..Limits::default() }, "too_many_cells"),
        ("shapes", Limits { max_shapes: 40, ..Limits::default() }, "too_many_shapes"),
        ("shapes in a part", Limits { max_shapes_per_part: 30, ..Limits::default() }, "too_many_shapes_in_a_part"),
        ("depth", Limits { max_shape_depth: 1, ..Limits::default() }, "shapes_too_deep"),
        ("bytes of XML", Limits { max_xml_bytes: 12_000, ..Limits::default() }, "too_much_xml"),
    ] {
        let error = refused_both_ways(what, &bytes, &limits);
        assert_eq!(error.class(), class, "{what}: {error}");
    }
}

#[test]
fn a_shape_that_says_another_namespace_after_ten_thousand_is_kept_where_it_stood_both_ways() {
    let other = "<Shape xmlns=\"urn:other\" ID=\"10000\"><Cell N=\"PinX\" V=\"1\"/></Shape>";
    let shapes: String = (0..9_999).map(|id| shape(id, "")).chain([other.to_owned(), shape(10_001, "")]).collect();
    let (doc, _) = read_both_ways("another namespace", &file_of(&list_of(&shapes)), &Limits::default());
    let page = doc.pages.get(0).unwrap();
    assert_eq!((page.shapes.len(), page.shapes.get(9_999).map(|shape| shape.id)), (10_000, Some(10_001)));
    let kept = crate::read::held::held::dump(crate::read::held::held::rest(&page.ext.get().expect("the page's slot").vsdx, "Shapes")[0]);
    assert_eq!(kept, format!(" [after 9999] <n>{other}</n>"));
}

// ------------------------------------------------------------------------------------------------------------------------------ what is held

#[test]
fn a_large_page_holds_one_shape_at_a_time() {
    // 20,000 shapes of 101 items each, whose sheets are equal: the model is some 11 MB, the tree of the page some 280 MB, and its parse asks for 736 MB of room.
    let cells: String = (0..33).map(|i| cell(&format!("C{i}"), "1")).collect();
    let shapes: String = (0..20_000).map(|id| shape(id, &cells)).collect();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build();
    let (result, report) = read_partial(&bytes, &Limits::default());
    let doc = result.expect("the drawing reads");
    let stats = &report.stats;
    assert_eq!(doc.pages.get(0).unwrap().shapes.len(), 20_000);
    assert!(stats.max_xml_items > 2_000_000, "the items are those of the part: {stats:?}");
    assert!(stats.memory_peak < stats.memory_bytes + 1024 * 1024, "more than the model and a shape was held: {stats:?}");
    assert!(stats.max_tree_bytes < 64 * 1024, "the largest tree is a shape's: {stats:?}");
}

#[test]
fn every_tree_that_is_made_of_a_streamed_page_is_held_in_the_pool_whatever_the_pool_is() {
    // A hundred shapes, each a chain of 190 nested elements: the dearest tree for its items. For every pool from nothing to more than the page needs, the read is a read or a refusal for memory,
    // and no tree was made that the pool did not hold.
    let chain = format!("{}{}", "<a>".repeat(190), "</a>".repeat(190));
    let shapes: String = (0..100).map(|id| shape(id, &chain)).collect();
    let wide = utf16(&format!("<PageContents><Shapes>{shapes}</Shapes></PageContents>"), true);
    for bytes in [file_of(&list_of(&shapes)), file_of_bytes(&wide)] {
        let ((whole, report), parts) = shape_by_shape(&bytes, &Limits::default());
        assert_eq!((whole.is_ok(), parts), (true, 1), "the page is read shape by shape");
        let room = report.stats.file_bytes + report.stats.uncompressed_bytes + diacraft_vsdx::cost::GROWTH_BYTES;
        let (mut read, mut refused) = (0, 0);
        for step in 0..=60u64 {
            let max_memory = room + report.stats.memory_peak * step / 40;
            let ((result, report), _) = shape_by_shape(&bytes, &Limits { max_memory, ..Limits::default() });
            assert!(report.stats.max_tree_bytes <= report.stats.memory_peak, "step {step}: {:?}", report.stats);
            match result {
                Ok(_) => read += 1,
                Err(e) => {
                    assert_eq!(e.class(), "too_much_memory", "step {step}");
                    assert!(e.to_string().contains(&format!("more than {max_memory} bytes of memory")), "step {step}: {e}");
                    refused += 1;
                }
            }
        }
        assert!(read > 5 && refused > 5, "the pools cover both ends: {read} reads, {refused} refusals");
    }
}

#[test]
fn a_page_whose_tree_the_pool_cannot_hold_is_read_shape_by_shape() {
    let shapes: String = (0..400).map(typical_shape).collect();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build();
    let (_, report) = from_trees(&bytes, &Limits::default());
    let room = report.stats.file_bytes + report.stats.uncompressed_bytes + diacraft_vsdx::cost::GROWTH_BYTES;
    let limits = Limits { max_memory: room + report.stats.memory_bytes + 2_000_000, ..Limits::default() };
    assert_eq!(from_trees(&bytes, &limits).0.expect_err("the tree has no room").class(), "too_much_memory");
    let ((read, _), _) = shape_by_shape(&bytes, &limits);
    assert_eq!(read.expect("one shape has").pages.get(0).unwrap().shapes.len(), 400);
}

// ------------------------------------------------------------------------------------------------------------------------------ beside other parts

#[test]
fn a_large_part_among_small_ones_is_read_alike_on_one_thread_and_on_eight() {
    let page = |builder: VsdxBuilder, (id, count): (u32, u32)| {
        let shapes: String = (0..count).map(|i| typical_shape(id * 10_000 + i)).collect();
        builder.page(PageSpec::new(id, &format!("Page {id}")).shapes(&shapes))
    };
    let bytes = [(1, 40), (2, 40), (3, 600), (4, 40), (5, 40), (6, 40)].into_iter().fold(VsdxBuilder::new(), page).build();
    // The one page of 600 shapes is over the size, and no other.
    let read = |threads: usize| -> (Outcome, u64, u64) {
        work::reset();
        let streamed = work::parts_streamed();
        let outcome = work::streaming_from(512 * 1024, || read_partial(&bytes, &Limits { threads, ..Limits::default() }));
        (outcome, work::parts_streamed() - streamed, work::trees_taken_ahead())
    };
    let _waits = WaitForTheWorkAhead::on();
    let (alone, streamed, taken) = read(1);
    assert_eq!((alone.0.as_ref().map(|doc| doc.pages.len()), streamed, taken), (Ok(6), 1, 0));
    for threads in [2, 8] {
        let (outcome, streamed, taken) = read(threads);
        assert!(outcome == alone, "{threads} threads: another document or report");
        assert_eq!((streamed, taken), (1, 5), "{threads} threads: the small parts are parsed ahead, and none is asked for the large one");
    }
    let (tree, tree_report) = from_trees(&bytes, &Limits::default());
    assert!(tree == alone.0);
    assert_eq!(without_the_trees(tree_report), without_the_trees(alone.1));
}
