//! **A file that uses DiaCraft's own prefix and declares it nowhere** (0.2.8 wrote such files: a comment on a second page stood under the prefixes of the first). The reader takes `diacraft:` for what it
//! is written for, so the comment is there; opening is no edit; and the first save that writes the file declares the prefix on the root of the part, after which every program that knows namespaces reads
//! it. Any other prefix that nothing declares stays a fault of the file, and `diacraft:` bound to another namespace stays another program's.
//!
//! The files are composed by hand: two pages with a comment on each, the first under a declaration of its own and the second under none.

use std::sync::Arc;

use diacraft_container::xml;
use diacraft_doc::{Comment, DIACRAFT_URN, Document};
use diacraft_odg::{Form, Limits, OriginalPackage, ReadReport, WriteOptions, Written, read, write_with};

use crate::package::flat::Flat;
use crate::support::drawing::{Drawing, settings};
use crate::write::plan::write_core::{Open, move_by, open_bytes, part, real};
use crate::write::plan::write_prefixes::unbound;
use crate::write::splice::comments_write::add;
use crate::write::splice::scaled_save::items;

const RECT: &str = r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#;

/// The edits that a flat drawing takes: every one but a page taken away or renamed.
const FLAT_EDITS: usize = 5;

/// Edits of each part of a file: of the page with the fault, of the other page, of the comments, of what stands beside the pages, and of no part of the drawing's two.
const EDITS: [Edit; 7] = [
    ("the shape of the first page", |doc| move_by(doc, 0, 1, 1.0, 0.5)),
    ("the shape of the second page", |doc| move_by(doc, 1, 1, 1.0, 0.5)),
    ("a comment more on the second page", |doc| {
        let page = doc.pages.get(1).unwrap().id;
        add(doc, page, Some(1), None, "Bo", "Three");
    }),
    ("the words of the second comment", |doc| {
        doc.comments.edit(2, "Two, edited", Arc::from("2031-06-01T00:00:00Z")).unwrap();
    }),
    ("the title", |doc| doc.title = Arc::from("A title")),
    ("the first page taken away", |doc| {
        let first = doc.pages.get(0).unwrap().id;
        doc.comments.remove_page(first);
        doc.pages.remove(0);
    }),
    ("the name of a page", |doc| Arc::make_mut(doc.pages.get_mut(1).unwrap()).name = Arc::from("Renamed")),
];

type Edit = (&'static str, fn(&mut Document));

/// What a file says of a comment: the text, the author, the initials, the two dates, the page's place and the shape.
type Said = (String, String, String, String, Option<String>, Option<usize>, Option<u32>);

/// The declaration of the prefix, as a start tag holds it.
fn declaration() -> String {
    format!(" xmlns:diacraft=\"{DIACRAFT_URN}\"")
}

/// A drawing whose root declares every prefix but DiaCraft's, as the files of DiaCraft do.
fn bare() -> Drawing {
    let mut drawing = Drawing::a4();
    drawing.ns = drawing.ns.replace(&declaration(), "");
    assert!(!drawing.ns.contains("diacraft"), "{}", drawing.ns);
    drawing
}

/// A comment with DiaCraft's attributes under `prefix`, `declared` on its own tag.
fn comment(prefix: &str, declared: &str, (id, text): (u32, &str)) -> String {
    format!(
        concat!(
            r#"<office:annotation{d} svg:x="5cm" svg:y="2cm" {p}:version="1" {p}:id="{id}" {p}:shape="1" {p}:edited="2031-05-01T00:00:0{id}Z">"#,
            r#"<dc:creator>Ada {id}</dc:creator><dc:date>2031-03-07T20:05:0{id}Z</dc:date><meta:creator-initials>A{id}</meta:creator-initials><text:p>{text}</text:p></office:annotation>"#
        ),
        d = declared,
        p = prefix,
        id = id,
        text = text
    )
}

/// The damaged file: the comment of the first page under a declaration on its tag, and that of the second under `prefix`, which `declared` declares or nothing does.
fn with_second(prefix: &str, declared: &str) -> Drawing {
    let first = comment("diacraft", &declaration(), (1, "One"));
    bare().page(&format!("{RECT}{first}")).page(&format!("{RECT}{}", comment(prefix, declared, (2, "Two"))))
}

fn damaged() -> Drawing {
    with_second("diacraft", "")
}

/// The package of a drawing whose lengths are fifty times those on paper, which a save measures on another copy of the file.
fn scaled(mut drawing: Drawing) -> Vec<u8> {
    drawing.settings = Some(settings(&items(50)));
    drawing.bytes()
}

/// The bytes of a drawing as a package and as a flat document.
fn both_forms(drawing: &Drawing) -> [(&'static str, Vec<u8>); 2] {
    [("package", drawing.bytes()), ("flat", Flat::of(drawing).bytes())]
}

/// What a file says of its comments, page by page.
fn said(doc: &Document) -> Vec<Said> {
    let of = |c: &Arc<Comment>| {
        let author = doc.comments.author(c.author).expect("an author");
        let page = doc.pages.iter().position(|page| page.id == c.page);
        (
            c.text.to_string(),
            author.name.to_string(),
            author.initials.to_string(),
            c.date.to_string(),
            c.edit_date.as_deref().map(str::to_owned),
            page,
            c.shape,
        )
    };
    doc.comments.iter().map(of).collect()
}

/// The parts of a file whose names are read by their namespaces, each with its name.
fn parts_of(bytes: &[u8]) -> Vec<(&'static str, String)> {
    if diacraft_odg::sniff_form(bytes).is_some_and(|(_, form)| form == Form::Flat) {
        return vec![("the document", String::from_utf8(bytes.to_vec()).unwrap())];
    }
    vec![("content.xml", part(bytes, "content.xml")), ("styles.xml", part(bytes, "styles.xml"))]
}

/// The names of a file that no program that knows namespaces takes.
fn faults(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    for (name, text) in parts_of(bytes) {
        let tree = xml::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
        out.extend(unbound(&tree, &["xml"]).into_iter().map(|fault| format!("{name}: {fault}")));
    }
    out
}

/// Saves the edited drawing, and holds the file made to be whole for every program, to hold the drawing's comments, and to be saved again with no edit.
#[track_caller]
fn saved_whole(what: &str, o: &Open) -> Written {
    let made = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(made.edited, "{what}: an edit");
    assert_eq!(faults(&made.bytes), Vec::<String>::new(), "{what}");
    assert_eq!(said(&open_bytes(made.bytes.clone()).doc), said(&o.doc), "{what}: the comments of the file made");
    let again = real(&o.doc, &made.bytes, &made.index).unwrap_or_else(|e| panic!("{what}, again: {e}"));
    assert!(!again.edited && again.bytes == made.bytes, "{what}: a second save with nothing changed");
    made
}

/// The comment under the prefix is read with its author, its dates, its shape and its words, on its page, as it is from a file that declares the prefix. Nothing of it is kept as markup.
#[test]
fn a_comment_under_our_prefix_that_nothing_declares_is_read() {
    let whole = with_second("diacraft", &declaration());
    for ((form, bytes), (_, whole)) in both_forms(&damaged()).into_iter().zip(both_forms(&whole)) {
        assert_eq!(faults(&bytes).len(), 4, "{form}: the file is damaged");
        let (doc, report) = read(&bytes, &Limits::default()).unwrap();
        let (expected, _) = read(&whole, &Limits::default()).unwrap();
        assert_eq!(said(&doc), said(&expected), "{form}");
        let two = ("Two".into(), "Ada 2".into(), "A2".into(), "2031-03-07T20:05:02Z".into(), Some("2031-05-01T00:00:02Z".into()), Some(1), Some(1));
        assert_eq!(said(&doc).get(1), Some(&two), "{form}");
        assert_eq!((report.kept("annotation"), report.warned("annotation_kept")), (0, 0), "{form}: {:?}", report.warnings);
    }
}

/// Only this prefix, spelled so, and only where nothing binds it: another spelling, another program's prefix, and ours bound to another namespace on the element, on its page or on the root leave the
/// comment where it is, and a save writes no declaration for them.
#[test]
fn another_prefix_and_ours_bound_elsewhere_stay_as_they_are() {
    let elsewhere = r#" xmlns:diacraft="urn:example:other""#;
    let on_page =
        |drawing: Drawing| Drawing { pages: drawing.pages.replacen("draw:name=\"page2\"", &format!("draw:name=\"page2\"{elsewhere}"), 1), ..drawing };
    let on_root = |drawing: Drawing| Drawing { ns: format!("{}{elsewhere}", drawing.ns), ..drawing };
    let cases = [
        ("a capital letter", with_second("Diacraft", "")),
        ("a number", with_second("diacraft1", "")),
        ("another program's", with_second("example", "")),
        ("ours bound on the element", with_second("diacraft", elsewhere)),
        ("ours bound on the page", on_page(damaged())),
        ("ours bound on the root", on_root(damaged())),
    ];
    for (what, drawing) in cases {
        for (form, bytes) in both_forms(&drawing) {
            let what = format!("{what}, {form}");
            let before = faults(&bytes);
            let mut o = open_bytes(bytes);
            let texts: Vec<String> = said(&o.doc).into_iter().map(|c| c.0).collect();
            assert_eq!(texts, ["One"], "{what}");
            move_by(&mut o.doc, 0, 1, 1.0, 0.5);
            let made = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(faults(&made.bytes), before, "{what}: what the file lacked it lacks");
            let count = |bytes: &[u8]| parts_of(bytes).iter().map(|(_, text)| text.matches(declaration().as_str()).count()).sum::<usize>();
            assert_eq!(count(&made.bytes), count(&o.bytes), "{what}: no declaration is written");
        }
    }
}

/// Opening is no edit: the save of a drawing that nobody changed is the file, byte for byte, with its fault.
#[test]
fn a_save_without_an_edit_is_the_file_itself() {
    for (form, bytes) in both_forms(&damaged()).into_iter().chain([("scaled", scaled(damaged()))]) {
        let o = open_bytes(bytes);
        let made = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert!(!made.edited && made.bytes == o.bytes, "{form}");
    }
}

/// The first save of an edit declares the prefix, whatever the edit is of, also where it is of no part that uses it: the title is in `meta.xml`.
#[test]
fn the_first_save_of_an_edit_declares_the_prefix() {
    for (at, (what, edit)) in EDITS.into_iter().enumerate() {
        let forms = both_forms(&damaged()).into_iter().chain([("scaled", scaled(damaged()))]);
        for (form, bytes) in forms.filter(|(form, _)| *form != "flat" || at < FLAT_EDITS) {
            let mut o = open_bytes(bytes);
            edit(&mut o.doc);
            let what = format!("{what}, {form}");
            let made = saved_whole(&what, &o);
            let text = &parts_of(&made.bytes)[0].1;
            let root = &text[text.find("<office:document").unwrap()..];
            let root = &root[..root.find('>').unwrap()];
            assert_eq!(root.matches(declaration().as_str()).count(), 1, "{what}: on the root, once: {root}");
        }
    }
}

/// `styles.xml` is a part of its own: its fault is mended by a save that writes the other part alone, and a style of a shape under the prefix gives the shape what it says.
#[test]
fn the_other_part_is_mended_by_the_same_save_and_a_style_under_the_prefix_is_read() {
    let mut drawing = bare();
    drawing.styles_auto.push_str(
        r#"<style:style style:name="Mgr1" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="7"/></style:style>"#,
    );
    drawing.auto.push_str(
        r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="9"/></style:style>"#,
    );
    let drawing = drawing.page(&RECT.replace("<draw:rect", r#"<draw:rect draw:style-name="gr1""#));
    for (form, bytes) in both_forms(&drawing) {
        assert_eq!(faults(&bytes).len(), 4, "{form}");
        let mut o = open_bytes(bytes);
        let ids: Vec<u32> = o.doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert_eq!(ids, [9], "{form}: the number that the style says");
        move_by(&mut o.doc, 0, 9, 1.0, 0.5);
        saved_whole(form, &o);
    }
}

/// An element of ours: the data that a flat drawing holds beside its pages, under the prefix that neither it nor the root declares, is what it is under a declared one.
#[test]
fn an_element_under_the_prefix_is_read() {
    let mut o = open_bytes(Flat::of(&bare().page(RECT)).bytes());
    Arc::make_mut(&mut o.doc.props).hyperlink_base = Some(Arc::from("https://example.com/"));
    let made = real(&o.doc, &o.bytes, &o.index).unwrap();
    let text = String::from_utf8(made.bytes.clone()).unwrap();
    let element = format!("<diacraft:document{}", declaration());
    // (The fragment in it is a document of its own, which declares what it uses.)
    assert_eq!(text.matches(&element).count(), 2, "the drawing has data of ours: {text}");
    let undeclared = text.replacen(&element, "<diacraft:document", 1);
    assert!(faults(undeclared.as_bytes()).contains(&"the document: diacraft:document".to_owned()), "{undeclared}");
    let mut read = open_bytes(undeclared.into_bytes());
    assert_eq!(read.doc.props.hyperlink_base.as_deref(), Some("https://example.com/"));
    Arc::make_mut(&mut read.doc.props).hyperlink_base = Some(Arc::from("https://example.org/"));
    let made = saved_whole("the base of the links", &read);
    assert_eq!(open_bytes(made.bytes).doc.props.hyperlink_base.as_deref(), Some("https://example.org/"));
}

fn flat_of(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions { form: Some(Form::Flat), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"))
}

/// A package saved as a flat document is a file that the save makes, so it is whole with an edit and without one.
#[test]
fn a_package_saved_as_a_flat_document_is_whole() {
    let mut o = open_bytes(damaged().bytes());
    for edited in [false, true] {
        if edited {
            move_by(&mut o.doc, 1, 1, 1.0, 0.5);
        }
        let made = flat_of(&o);
        assert_eq!(faults(&made.bytes), Vec::<String>::new(), "edited {edited}");
        assert_eq!(said(&open_bytes(made.bytes.clone()).doc), said(&o.doc), "edited {edited}");
        let original = OriginalPackage { bytes: &made.bytes, index: &made.index };
        let again = write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("edited {edited}, again: {e}"));
        assert!(!again.edited && again.bytes == made.bytes, "edited {edited}: a second save with nothing changed");
    }
}

/// A file with `count` shapes whose styles hold attributes of ours, the prefix declared on the root or not.
fn many(count: usize, declared: bool) -> Drawing {
    let mut drawing = bare();
    if declared {
        drawing.ns.push_str(&declaration());
    }
    let mut shapes = String::new();
    for at in 0..count {
        let own: String = (0..20).map(|n| format!(" diacraft:x{n}=\"{at}\"")).collect();
        drawing.auto.push_str(&format!(
            r#"<style:style style:name="gr{at}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="{}"{own}/></style:style>"#,
            at + 1
        ));
        shapes.push_str(&RECT.replace("<draw:rect", &format!(r#"<draw:rect draw:style-name="gr{at}""#)));
    }
    // The other part too, so that both roots lack the declaration or have it.
    drawing
        .styles_auto
        .push_str(r#"<style:style style:name="Mgr1" style:family="graphic"><style:graphic-properties diacraft:id="7"/></style:style>"#);
    drawing.page(&shapes)
}

/// A file full of such attributes is charged as one that declares the prefix, and refused at the same limit.
#[test]
fn a_file_full_of_such_attributes_costs_what_one_that_declares_the_prefix_does() {
    let cost = |report: &ReadReport| (report.work.items, report.work.attributes, report.work.elements, report.work.style_steps, report.stats.cells);
    for ((form, without), (_, with)) in both_forms(&many(400, false)).into_iter().zip(both_forms(&many(400, true))) {
        let ((doc, charged), (expected, declared)) = (read(&without, &Limits::default()).unwrap(), read(&with, &Limits::default()).unwrap());
        assert_eq!(cost(&charged), cost(&declared), "{form}");
        assert_eq!(doc.pages, expected.pages, "{form}");
        assert_eq!(doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).max(), Some(400), "{form}: the attributes are read");
        let items = usize::try_from(declared.work.items).unwrap();
        for (room, class) in [(items, None), (items - 1, Some("limit"))] {
            let limits = Limits { max_items: room, ..Limits::default() };
            let refused = |bytes: &[u8]| read(bytes, &limits).err().map(|e| e.class());
            assert_eq!(refused(&without).is_some(), class.is_some(), "{form}, {room} items");
            assert_eq!(refused(&without), refused(&with), "{form}, {room} items");
        }
    }
}
