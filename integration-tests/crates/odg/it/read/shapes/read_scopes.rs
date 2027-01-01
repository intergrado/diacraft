//! **A read that keeps, notes or skips each shape of the pages, or keeps little of it.** A noted shape says of itself in the index what a kept one says, and is no shape of the drawing. A bare one says
//! so too, and stays on its page with what a save asks of it. A skipped one takes its number, and nothing of it is built. Whatever becomes of its neighbours, a kept shape is the shape that a plain
//! read gives.
//!
//! Every test compares a read by scope with the plain read of the same file.

use std::collections::BTreeSet;

use diacraft_doc::{Connect, Document, Shape, ShapeList, ShapeType};
use diacraft_odg::test_support::entries;
use diacraft_odg::test_support::scopes::{self, InParts, Part};
use diacraft_odg::{Limits, PageSource, ReadReport, read, read_partial};

use crate::ext::carry::written;
use crate::ext::docfile_cost::file_of;
use crate::package::flat::Flat;
use crate::read::held::held_package_alone::everything;
use crate::read::read_costs_b::saved_by_0_2_8;
use crate::read::shapes::del_markers::earlier_build;
use crate::support::carry_model::vsdx_model;
use crate::support::drawing::{Drawing, only, page};
use crate::write::plan::write_core::{open, real};
use crate::write::shapes::write_groups_face::faced;
use crate::write::shapes::write_new::push_shape;

/// The sample that holds an element for a deleted-member marker, which only the whole shape tells from any other.
const WITH_A_MARKER: &str = "a file with an element for a deleted-member marker";

/// The styles of [`LEANING`]: one that carries an `ID`, one of a group's own figure, and two that a shape's text and a second shape name.
const LEANING_STYLES: &str = concat!(
    r##"<style:style style:name="own" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#336699" diacraft:version="1" diacraft:id="4"/></style:style>"##,
    r##"<style:style style:name="figure" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffcc00" diacraft:face="1"/></style:style>"##,
    r##"<style:style style:name="para" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"##,
    r##"<style:style style:name="run" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"##,
);

/// Shapes that lean on one another and on what stands between them, with groups that hold nothing and are no shapes of the drawing: an `ID` that three shapes claim, an order by `draw:z-index`, markup kept between the shapes, hyperlinks with nodes before, between and
/// after their shapes and an `xml:id` that is the first shape's, a group in a group, a group's own figure, a connector glued to a member of a group and one glued to that connector.
const LEANING: &str = concat!(
    r#"<draw:zz-before draw:a="1"/>"#,
    r#"<draw:rect xml:id="r1" draw:id="r1" draw:style-name="own" draw:z-index="9" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#,
    r#"<draw:ellipse svg:x="4cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#,
    r#"<draw:g draw:name="nothing"><draw:g/></draw:g>"#,
    r#"<draw:zz-between draw:a="2"/>"#,
    r#"<draw:rect draw:style-name="own" svg:x="7cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p text:style-name="para">a<text:span text:style-name="run">b</text:span></text:p></draw:rect>"#,
    r#"<draw:rect draw:z-index="1" svg:x="7cm" svg:y="3cm" svg:width="2cm" svg:height="1cm"/>"#,
    r#"<draw:a xlink:href="http://example.org/1" xml:id="link1"><draw:zz-one/><draw:rect svg:x="1cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/><draw:zz-two/>"#,
    r#"<draw:g draw:name="linked"><draw:rect svg:x="3cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/><draw:zz-in-the-group/></draw:g><draw:zz-three/></draw:a>"#,
    r#"<draw:a xlink:href="http://example.org/2"><draw:rect svg:x="5cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/><draw:zz-four/></draw:a>"#,
    r#"<draw:g draw:name="outer"><draw:g draw:name="inner"><draw:rect xml:id="m1" draw:id="m1" draw:style-name="own" svg:x="1cm" svg:y="8cm" svg:width="2cm" svg:height="1cm"/>"#,
    r#"<draw:ellipse svg:x="4cm" svg:y="8cm" svg:width="2cm" svg:height="1cm"/></draw:g><draw:g draw:name="nothing in the group"/>"#,
    r#"<draw:custom-shape draw:style-name="figure" svg:x="0.5cm" svg:y="7cm" svg:width="9cm" svg:height="4cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#,
    r#"<draw:rect svg:x="7cm" svg:y="8cm" svg:width="2cm" svg:height="1cm"/></draw:g>"#,
    r#"<draw:connector xml:id="c1" draw:id="c1" svg:x1="3cm" svg:y1="1.5cm" svg:x2="1cm" svg:y2="8.5cm" draw:start-shape="r1" draw:start-glue-point="1" draw:end-shape="m1" draw:end-glue-point="3"/>"#,
    r#"<draw:connector svg:x1="2.2cm" svg:y1="4.4cm" svg:x2="10cm" svg:y2="4.4cm" draw:start-shape="c1"/>"#,
    r#"<draw:zz-after draw:a="3"/>"#,
);

/// The kinds of thing a page can hold that the memory tests read.
#[cfg(target_os = "linux")]
const KINDS: [&str; 26] = [
    "rect",
    "rect_text",
    "ellipse",
    "circle",
    "line",
    "polygon",
    "polyline",
    "path",
    "custom_shape",
    "custom_equations",
    "glue_point",
    "text_box",
    "picture",
    "object",
    "connector",
    "connector_glued",
    "group",
    "turned",
    "link",
    "measure",
    "foreign_attr",
    "foreign_child",
    "span",
    "style_auto",
    "shadow",
    "formula_nodes",
];

/// A page of a drawing read whole: its place in the drawing, where it came from, and the ordinal and the shape of each at its top level.
struct Whole<'d> {
    at: usize,
    source: PageSource,
    shapes: Vec<(u32, &'d Shape)>,
}

fn leaning() -> Drawing {
    Drawing::a4().auto(LEANING_STYLES).page(LEANING)
}

/// A file DiaCraft saved whose group draws a figure of its own.
fn with_a_figure() -> Vec<u8> {
    let mut o = open(&Drawing::a4().page(r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, faced(first, None));
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// A file whose groups say what they are in DiaCraft's document file alone: one that holds nothing and has its frame there, and one with a second member that is its master's to show.
fn told_by_the_document_file() -> Vec<u8> {
    let of_a_master = r#"<style:style style:name="member" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:master-shape="7"/></style:style>"#;
    let page = concat!(
        r#"<draw:g draw:name="framed"/>"#,
        r#"<draw:g draw:name="instance"><draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#,
        r#"<draw:rect draw:style-name="member" svg:x="5cm" svg:y="3cm" svg:width="2cm" svg:height="1cm"/></draw:g>"#,
        r#"<draw:rect svg:x="1cm" svg:y="6cm" svg:width="2cm" svg:height="1cm"/>"#,
    );
    let entries = concat!(
        r#"<diacraft:group page="page1" name="framed"><diacraft:sheet><diacraft:Cell N="PinX" V="3"/><diacraft:Cell N="PinY" V="4"/>"#,
        r#"<diacraft:Cell N="Width" V="2"/><diacraft:Cell N="Height" V="1"/></diacraft:sheet></diacraft:group>"#,
        r#"<diacraft:group page="page1" name="instance"><diacraft:from-master place="1"/></diacraft:group>"#,
    );
    let mut d = Drawing::a4().auto(of_a_master).page(page);
    d.files.push(("DiaCraft/document.xml".to_owned(), file_of(entries).into_bytes()));
    d.bytes()
}

/// The files the tests read, each with a name: every kind of thing a page holds, in a package and in a flat file, and files that DiaCraft saved.
pub(crate) fn samples() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    let mut both = |what: &str, drawing: &Drawing| {
        out.push((what.to_owned(), drawing.bytes()));
        out.push((format!("{what}, in a flat file"), Flat::of(drawing).bytes()));
    };
    both("shapes that lean on one another", &leaning());
    both("one of each kind", &everything(2));
    #[cfg(target_os = "linux")]
    for kind in KINDS {
        both(kind, &crate::read::memory_counted::drawing_of(kind, 3));
    }
    out.push(("a drawing of a VSDX file".to_owned(), written(&vsdx_model())));
    out.push(("a file of 0.2.8".to_owned(), saved_by_0_2_8()));
    out.push(("a group with a figure".to_owned(), with_a_figure()));
    out.push(("groups told by the document file".to_owned(), told_by_the_document_file()));
    out.push((WITH_A_MARKER.to_owned(), earlier_build()));
    out
}

#[track_caller]
pub(crate) fn plain(what: &str, bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: not read: {e}"))
}

#[track_caller]
fn in_parts(what: &str, bytes: &[u8], choose: impl Fn(PageSource, u32) -> Part) -> InParts {
    scopes::read(bytes, &Limits::default(), choose).unwrap_or_else(|e| panic!("{what}: not read: {e}"))
}

/// The shapes at the top level of `list` that are shapes of the drawing: a deleted-member marker is none.
fn live(list: &ShapeList) -> Vec<&Shape> {
    list.iter().map(|shape| &**shape).filter(|shape| !shape.del).collect()
}

fn pages_of<'d>(doc: &'d Document, report: &ReadReport) -> Vec<Whole<'d>> {
    let of = |(at, page): (usize, &'d std::sync::Arc<diacraft_doc::Page>)| {
        let index = report.index.page(at).expect("an entry for each page");
        let shapes = live(&page.shapes).into_iter().map(|shape| (index.ordinal(shape.id).expect("an ordinal"), shape)).collect();
        Whole { at, source: index.source, shapes }
    };
    doc.pages.iter().enumerate().map(of).collect()
}

/// `doc` with no shape and no connection on its pages.
fn with_empty_pages(doc: &Document) -> Document {
    let mut doc = doc.clone();
    for at in 0..doc.pages.len() {
        let page = std::sync::Arc::make_mut(doc.pages.get_mut(at).unwrap());
        page.shapes = ShapeList::new();
        page.connects = diacraft_doc::Connects::new();
    }
    doc
}

/// What an index says that does not depend on what the shapes hold: of each page its elements, its high-water mark, the elements kept, the figures of groups and the copies, and each shape's ordinal.
fn numbers(doc: &Document, report: &ReadReport) -> Vec<String> {
    fn ids(list: &ShapeList, out: &mut Vec<u32>) {
        for shape in list.iter().filter(|shape| !shape.del) {
            out.push(shape.id);
            ids(&shape.children, out);
        }
    }
    let of = |at: usize| {
        let page = report.index.page(at).unwrap();
        let mut held = Vec::new();
        ids(&doc.pages.get(at).unwrap().shapes, &mut held);
        let ordinals: Vec<_> = held.iter().map(|id| (id, page.ordinal(*id))).collect();
        let whole = (page.elements(), page.high_water(), page.modelled(), page.kept(), page.faces(), page.copies());
        format!("{:?} {whole:?} {ordinals:?}", page.source)
    };
    (0..report.index.pages()).map(of).collect()
}

/// The rows of the page for the glued ends that the file states, those of `from` and of what is in it.
fn rows_of(doc: &Document, at: usize, from: &Shape) -> Vec<Connect> {
    fn holds(shape: &Shape, id: u32) -> bool {
        shape.id == id || shape.children.iter().any(|member| holds(member, id))
    }
    doc.pages.get(at).unwrap().connects.iter().filter(|row| !row.derived && holds(from, row.from_sheet)).cloned().collect()
}

/// Each group of `list`, the ones in other groups too, before its members: the group round it, and the group without its members.
fn groups_of(list: &ShapeList, within: Option<u32>, out: &mut Vec<(Option<u32>, Shape)>) {
    for shape in list.iter().filter(|shape| shape.kind == ShapeType::Group && !shape.del) {
        let mut own = Shape::clone(shape);
        own.children = ShapeList::new();
        out.push((within, own));
        groups_of(&shape.children, Some(shape.id), out);
    }
}

fn number_of(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("shape {} has no {cell}", shape.id))
}

// --------------------------------------------------------------------------------------------------------------------------------------- a noted shape

#[test]
fn a_noted_shape_says_in_the_index_what_a_kept_one_says_and_is_no_shape_of_the_drawing() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let noted = in_parts(&what, &bytes, |_, _| Part::Note);
        assert!(noted.doc.pages.iter().all(|page| live(&page.shapes).is_empty()), "{what}: a shape stays in the drawing");
        assert_eq!(entries::same(&report.index, &noted.report.index), Ok(()), "{what}");
        assert_eq!(noted.report.work.shapes_built, report.work.shapes_built, "{what}: shapes built");
        assert!(with_empty_pages(&noted.doc) == with_empty_pages(&doc), "{what}: what the drawing holds beside its shapes is another");
    }
}

#[test]
fn a_read_that_is_asked_to_keep_every_shape_is_the_plain_read() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let kept = in_parts(&what, &bytes, |_, _| Part::Keep);
        assert!(kept.doc == doc, "{what}: another drawing");
        // (The plain read of a file looks for a scale first, and counts what it parses for that.)
        let counted = |mut report: ReadReport| {
            report.work.package.xml_events = 0;
            report
        };
        assert_eq!(counted(kept.report.clone()), counted(report), "{what}");
        assert!(kept.groups(PageSource::Page(0)).is_empty() && kept.glue(PageSource::Page(0)).is_empty(), "{what}: nothing is noted");
    }
}

/// The save asks of a group what the file gives the group itself: its cells, its names and the markup it keeps, a hyperlink round it with what stands after it included.
#[test]
fn a_noted_group_leaves_its_own_cells_and_kept_markup_and_none_of_its_members() {
    let mut met = 0;
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let noted = in_parts(&what, &bytes, |_, _| Part::Note);
        for whole in pages_of(&doc, &report) {
            let mut groups = Vec::new();
            groups_of(&doc.pages.get(whole.at).unwrap().shapes, None, &mut groups);
            groups.sort_by_key(|(_, group)| report.index.ordinal(whole.at, group.id));
            let found = noted.groups(whole.source);
            assert_eq!(found.len(), groups.len(), "{what}, {:?}: groups noted", whole.source);
            for ((within, own), (found_within, found_own)) in groups.iter().zip(found) {
                assert_eq!((found_within, found_own), (*within, own), "{what}");
                met += 1;
            }
        }
    }
    assert!(met > 10, "the samples hold groups: {met}");
}

/// Of two shapes that show an SVG with the PNG beside it, the PNG of the one that is let go of is no longer held for a picture that the drawing does not show.
#[test]
fn the_picture_that_stands_for_the_one_of_a_noted_shape_goes_with_it() {
    let mut d = Drawing::a4().page(concat!(
        r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/a.svg"/><draw:image xlink:href="Pictures/a.png"/></draw:frame>"#,
        r#"<draw:frame svg:x="3cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/b.svg"/><draw:image xlink:href="Pictures/b.png"/></draw:frame>"#,
    ));
    for (name, side) in [("a", 8), ("b", 9)] {
        d.files.push((
            format!("Pictures/{name}.svg"),
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="8"><rect width="{side}" height="8"/></svg>"#).into_bytes(),
        ));
        d.files.push((format!("Pictures/{name}.png"), vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, side]));
    }
    let whole = d.read().0;
    assert_eq!(whole.stand_ins.bytes(), 18, "the plain read holds both");
    let one = in_parts("two pictures", &d.bytes(), |_, ordinal| if ordinal == 2 { Part::Keep } else { Part::Note });
    let shown = only(&one.doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture");
    assert_eq!(one.doc.stand_ins.png(shown).map(|png| png.part.to_string()).as_deref(), Some("Pictures/b.png"));
    assert_eq!(one.doc.stand_ins.bytes(), 9, "and the other's is let go of");
}

// ---------------------------------------------------------------------------------------------------------------------------------------- a bare shape

/// The shapes of a page that a save made are numbered, sorted and glued as those of a plain read, and little of each is held.
#[test]
fn a_bare_shape_is_on_its_page_with_what_a_save_asks_of_it_and_says_the_rest_in_the_index() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let read = in_parts(&what, &bytes, |_, _| Part::Bare);
        assert_eq!(entries::same(&report.index, &read.report.index), Ok(()), "{what}");
        assert!(with_empty_pages(&read.doc) == with_empty_pages(&doc), "{what}: what the drawing holds beside its shapes is another");
        for (whole, found) in doc.pages.iter().zip(read.doc.pages.iter()) {
            assert_eq!(found.connects, whole.connects, "{what}: the glued ends");
            assert_eq!(found.shapes.len(), whole.shapes.len(), "{what}: the shapes");
            for (whole, found) in whole.shapes.iter().zip(found.shapes.iter()) {
                assert_eq!(scopes::bare(found, true), scopes::bare(whole, true), "{what}");
            }
        }
    }
}

/// Where nothing asks where the shapes of a page stand, still less of each is held, and the index says the same.
#[test]
fn a_bare_shape_without_its_place_says_the_same_in_the_index() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let read = in_parts(&what, &bytes, |_, _| Part::BareWithNoPlace);
        assert_eq!(entries::same(&report.index, &read.report.index), Ok(()), "{what}");
        for (whole, found) in doc.pages.iter().zip(read.doc.pages.iter()) {
            let bare = |page: &diacraft_doc::Page| page.shapes.iter().map(|shape| scopes::bare(shape, false)).collect::<Vec<_>>();
            assert_eq!(bare(found), bare(whole), "{what}");
        }
    }
}

/// Of a drawing of many shapes with words and a look of their own, the shapes are held one at a time, and less than half of what they hold stays.
#[test]
fn bare_shapes_hold_less_than_half_of_what_whole_ones_do() {
    let look = concat!(
        r##"<style:style style:name="look" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#336699" draw:opacity="80%" draw:stroke="solid" svg:stroke-color="#003366" "##,
        r#"svg:stroke-width="0.05cm" fo:padding-left="0.1cm" fo:padding-right="0.1cm" fo:padding-top="0.1cm" fo:padding-bottom="0.1cm" draw:textarea-vertical-align="top"/></style:style>"#
    );
    let shape = r#"<draw:rect draw:style-name="look" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p>some words of the shape</text:p></draw:rect>"#;
    let bytes = Drawing::a4().auto(look).page(&shape.repeat(40)).bytes();
    let held = |part: Part| {
        let read = in_parts("many shapes", &bytes, move |_, _| part);
        let cells = read.doc.pages.iter().flat_map(|page| page.shapes.iter()).map(|shape| shape.sheet.cells.len()).sum::<usize>();
        (cells, read.report.work.most_shapes_held)
    };
    let ((whole, all), (bare, few)) = (held(Part::Keep), held(Part::Bare));
    assert!(bare * 2 < whole, "{bare} cells of {whole}");
    assert!(few < all, "{few} shapes at once, {all} in a plain read");
}

// ------------------------------------------------------------------------------------------------------------------------------------- a skipped shape

#[test]
fn a_skipped_shape_takes_its_number_and_is_not_built() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        let skipped = in_parts(&what, &bytes, |_, _| Part::Skip);
        assert!(skipped.doc.pages.iter().all(|page| live(&page.shapes).is_empty()), "{what}: a shape stays in the drawing");
        assert_eq!(numbers(&doc, &skipped.report), numbers(&doc, &report), "{what}");
        if what != WITH_A_MARKER {
            assert_eq!(skipped.report.work.shapes_built, 0, "{what}: shapes built");
        }
    }
}

/// An automatic style that a skipped shape names is not one that nothing names, and its picture is no file that nothing reads: neither is held beside the drawing, where the plain read holds none.
#[test]
fn what_a_skipped_shape_names_is_not_held_as_a_thing_that_nothing_names() {
    for (what, bytes) in samples() {
        let (doc, _) = plain(&what, &bytes);
        let skipped = in_parts(&what, &bytes, |_, _| Part::Skip);
        if what != WITH_A_MARKER {
            assert_eq!(skipped.report.work.shapes_built, 0, "{what}: shapes built");
        }
        let parts = |doc: &Document| doc.parts.iter().map(|part| part.name.to_string()).collect::<BTreeSet<_>>();
        let styles = |doc: &Document| {
            let held = doc.ext.get().map(|data| data.odf.styles.iter().map(|s| format!("{} {}", s.family, s.name)).collect::<BTreeSet<_>>());
            held.unwrap_or_default()
        };
        let more = |held: BTreeSet<String>, whole: BTreeSet<String>| held.difference(&whole).cloned().collect::<Vec<_>>();
        assert_eq!(more(parts(&skipped.doc), parts(&doc)), Vec::<String>::new(), "{what}: files");
        assert_eq!(more(styles(&skipped.doc), styles(&doc)), Vec::<String>::new(), "{what}: styles");
    }
}

/// DiaCraft's document file holds data for each group: the data of a skipped group is that group's, and no data of a group that is gone.
#[test]
fn the_data_of_a_skipped_group_is_not_told_to_be_of_a_group_that_is_gone() {
    let bytes = everything(3).bytes();
    let (_, whole) = plain("one of each kind", &bytes);
    let skipped = in_parts("one of each kind", &bytes, |_, _| Part::Skip);
    assert_eq!(skipped.report.work.shapes_built, 0);
    for class in ["diacraft_group_unclaimed", "diacraft_group_unknown"] {
        assert_eq!((whole.warned(class), skipped.report.warned(class)), (0, 0), "{class}: {:?}", skipped.report.warnings);
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------- a kept shape's neighbours

/// Each shape at the top level of a page, kept alone while the others are skipped or noted, is the one the plain read gives, with the same glue, and the page keeps the same markup at the same places.
#[test]
fn a_shape_kept_among_shapes_that_are_not_is_the_shape_of_the_plain_read() {
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        for whole in pages_of(&doc, &report) {
            for (ordinal, shape) in &whole.shapes {
                for others in [Part::Skip, Part::Note] {
                    let what = format!("{what}: shape {} of {:?} alone, the others {others:?}", shape.id, whole.source);
                    let alone = in_parts(&what, &bytes, |source, at| if (source, at) == (whole.source, *ordinal) { Part::Keep } else { others });
                    assert_eq!(alone.doc.pages.iter().map(|page| live(&page.shapes).len()).sum::<usize>(), 1, "{what}: one shape");
                    let page = alone.doc.pages.get(whole.at).unwrap();
                    assert_eq!(live(&page.shapes), [*shape], "{what}");
                    assert_eq!(rows_of(&alone.doc, whole.at, shape), rows_of(&doc, whole.at, shape), "{what}: its glue");
                    assert!(page.ext == doc.pages.get(whole.at).unwrap().ext, "{what}: the page's own markup");
                }
            }
        }
    }
}

/// The shapes kept stand in the order of the whole drawing, by `draw:z-index` and by their places in the file, whichever of them are let go of.
#[test]
fn the_shapes_kept_stand_in_the_order_they_have_in_the_whole_drawing() {
    let bytes = leaning().bytes();
    let (doc, report) = plain("leaning", &bytes);
    let order: Vec<(u32, u32)> = pages_of(&doc, &report).remove(0).shapes.iter().map(|(ordinal, shape)| (*ordinal, shape.id)).collect();
    assert!(!order.is_sorted(), "the drawing is not in the order of the file: {order:?}");
    for kept in 0..1u32 << order.len() {
        // Every choice of the shapes to keep; of the others every second one is skipped.
        let place = |ordinal: u32| order.iter().position(|(at, _)| *at == ordinal).expect("asked of a shape at the top level alone");
        let choose = |_, ordinal: u32| match place(ordinal) {
            at if kept >> at & 1 == 1 => Part::Keep,
            at if at % 2 == 0 => Part::Skip,
            _ => Part::Note,
        };
        let some = in_parts("a part of the shapes", &bytes, choose);
        let ids: Vec<u32> = live(&page(&some.doc, 0).shapes).iter().map(|shape| shape.id).collect();
        let want: Vec<u32> = order.iter().enumerate().filter(|(at, _)| kept >> at & 1 == 1).map(|(_, (_, id))| *id).collect();
        assert_eq!(ids, want, "{kept:#b}");
        assert_eq!(numbers(&doc, &some.report), numbers(&doc, &report), "{kept:#b}");
    }
}

/// A connector that is noted while the shapes it is glued to are skipped leaves the rows and the places of its ends that the plain read gives it: glued to a shape, to a member of a group and to another
/// connector.
#[test]
fn a_noted_connector_glued_to_a_skipped_shape_has_the_ends_of_the_plain_read() {
    let mut ends = 0;
    for (what, bytes) in samples() {
        let (doc, report) = plain(&what, &bytes);
        for whole in pages_of(&doc, &report) {
            for (ordinal, shape) in &whole.shapes {
                let want = rows_of(&doc, whole.at, shape);
                if want.is_empty() {
                    continue;
                }
                let noted = in_parts(&what, &bytes, |source, at| if (source, at) == (whole.source, *ordinal) { Part::Note } else { Part::Skip });
                let found = noted.glue(whole.source);
                assert_eq!(found.iter().map(|(row, _)| (*row).clone()).collect::<Vec<_>>(), want, "{what}: the rows of shape {}", shape.id);
                for (row, at) in found.iter().filter(|(row, _)| row.from_sheet == shape.id) {
                    let cells = if row.from_cell.as_deref() == Some("BeginX") { ["BeginX", "BeginY"] } else { ["EndX", "EndY"] };
                    assert_eq!(*at, Some((number_of(shape, cells[0]), number_of(shape, cells[1]))), "{what}: an end of shape {}", shape.id);
                    ends += 1;
                }
            }
        }
    }
    assert!(ends > 8, "the samples hold glued connectors: {ends}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------- hostile files

/// A group decides for its members: one asked for by itself is skipped with its group, and one that is not asked for is kept with it.
#[test]
fn a_group_decides_for_its_members_whatever_is_asked_for_them() {
    let d = leaning();
    let (doc, report) = d.read();
    let group = live(&page(&doc, 0).shapes).into_iter().find(|shape| shape.name_u.as_deref() == Some("outer")).expect("the group").clone();
    let at = report.index.ordinal(0, group.id).unwrap();
    let skipped = in_parts("the group skipped", &d.bytes(), |_, ordinal| if ordinal == at { Part::Skip } else { Part::Keep });
    let ids = |doc: &Document| live(&page(doc, 0).shapes).iter().map(|shape| shape.id).collect::<Vec<_>>();
    let rest: Vec<u32> = ids(&doc).into_iter().filter(|id| *id != group.id).collect();
    assert_eq!(ids(&skipped.doc), rest, "no member of the group stands on the page");
    assert_eq!(numbers(&doc, &skipped.report), numbers(&doc, &report));
    let kept = in_parts("the group kept", &d.bytes(), |_, ordinal| if ordinal == at { Part::Keep } else { Part::Skip });
    assert_eq!(live(&page(&kept.doc, 0).shapes), [&group], "with every member");
}

/// The sample holds what it says: a group with nothing in it that has a place, and an instance whose second member has an element and is no shape of the drawing. In the leaning drawing the groups with
/// nothing in them are no shapes, and their elements are kept.
#[test]
fn groups_with_nothing_in_them_and_members_left_to_a_master_are_what_the_plain_read_says_by_every_scope() {
    let (doc, report) = plain("told by the document file", &told_by_the_document_file());
    let shapes: Vec<_> = live(&page(&doc, 0).shapes).into_iter().map(|shape| (shape.name_u.as_deref(), shape.children.len())).collect();
    assert_eq!(shapes, [(Some("framed"), 0), (Some("instance"), 1), (None, 0)]);
    let index = report.index.page(0).unwrap();
    assert_eq!((index.elements(), index.modelled(), index.kept().len()), (5, 5, 0), "the element of the member left to the master has its place");
    assert!(index.high_water() < 10, "and its number is none of the drawing's: {}", index.high_water());
    let bytes = leaning().bytes();
    let (_, whole) = plain("leaning", &bytes);
    assert_eq!(whole.index.page(0).unwrap().kept().len(), 3, "the elements of the groups with nothing in them");
    for part in [Part::Skip, Part::Note, Part::Keep] {
        let some = in_parts("leaning", &bytes, |_, _| part);
        assert_eq!(some.report.not_kept.get("empty_group"), Some(&3), "{part:?}: what the drawing does not hold");
        assert_eq!(some.report.index.page(0).unwrap().kept(), whole.index.page(0).unwrap().kept(), "{part:?}");
    }
}

/// Groups nested as deep as a plain read takes them are read by every scope, and one deeper is refused by every scope in the plain read's words.
#[test]
fn groups_nested_past_the_limit_are_refused_by_every_scope_in_the_same_words() {
    let nested = |depth: usize| {
        let shapes = format!(r#"{}<draw:rect svg:width="1cm" svg:height="1cm"/>{}"#, "<draw:g>".repeat(depth), "</draw:g>".repeat(depth));
        Drawing::a4().page(&shapes).bytes()
    };
    for (depth, reads) in [(190, true), (191, false)] {
        let bytes = nested(depth);
        let plain = read(&bytes, &Limits::default());
        assert_eq!(plain.is_ok(), reads, "{depth} deep");
        let words = plain.err().map(|e| e.to_string());
        for part in [Part::Skip, Part::Note, Part::Keep] {
            let by_scope = scopes::read(&bytes, &Limits::default(), |_, _| part);
            if let Ok(some) = &by_scope {
                assert_eq!(live(&page(&some.doc, 0).shapes).len(), usize::from(part == Part::Keep), "{part:?}");
                assert_eq!(some.report.index.page(0).unwrap().elements(), 191, "{part:?}: the groups and the rectangle");
            }
            assert_eq!(by_scope.err().map(|e| e.to_string()), words, "{depth} deep, {part:?}");
        }
    }
}

/// An `ID` that every shape of a page claims is the first one's, kept or not, and the others are numbered round it.
#[test]
fn an_id_claimed_by_every_shape_stays_the_first_ones() {
    let style = r#"<style:style style:name="own" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="7"/></style:style>"#;
    let rect = |k: usize| format!(r#"<draw:rect draw:style-name="own" svg:x="{k}mm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#);
    let d = Drawing::a4().auto(style).page(&(0..60).map(rect).collect::<String>());
    let (doc, report) = d.read();
    assert_eq!(report.index.page(0).unwrap().copies().len(), 59);
    for part in [Part::Skip, Part::Note] {
        let some = in_parts("one ID", &d.bytes(), |_, ordinal| if ordinal % 3 == 0 { Part::Keep } else { part });
        assert_eq!(live(&page(&some.doc, 0).shapes).len(), 20, "{part:?}");
        assert_eq!(numbers(&doc, &some.report), numbers(&doc, &report), "{part:?}");
    }
}

/// What a shape cost stays spent when it is let go of: a file past the cap of items is refused as the plain read refuses it.
#[test]
fn a_noted_shape_gives_no_items_back() {
    let bytes = leaning().bytes();
    let (_, whole) = plain("leaning", &bytes);
    let noted = in_parts("leaning", &bytes, |_, _| Part::Note);
    assert!(live(&page(&noted.doc, 0).shapes).is_empty());
    assert_eq!(noted.report.work.items, whole.work.items);
    let short = Limits { max_items: usize::try_from(whole.work.items).unwrap() - 1, ..Limits::default() };
    let words = read(&bytes, &short).err().map(|e| e.to_string());
    assert!(words.is_some(), "one item short");
    assert_eq!(scopes::read(&bytes, &short, |_, _| Part::Note).err().map(|e| e.to_string()), words);
}

/// The files of a package are inflated on threads where the limits allow them, and a read by scope gives the same drawing and the same report at any number.
#[test]
fn a_read_by_scope_is_the_same_at_any_number_of_threads() {
    let mut d = everything(4);
    d.files.extend((0..12u8).map(|k| (format!("Objects/o{k}.dat"), vec![k; 200_000])));
    let bytes = d.bytes();
    let choose = |_, ordinal: u32| [Part::Skip, Part::Note, Part::Keep][ordinal as usize % 3];
    let on = |threads: usize| scopes::read(&bytes, &Limits { threads, ..Limits::default() }, choose).expect("the drawing reads");
    let one = on(1);
    let (whole, _) = read_partial(&bytes, &Limits::default());
    assert!(one.report.work.shapes_built > 0 && live(&page(&one.doc, 0).shapes).len() < live(&page(&whole.unwrap(), 0).shapes).len());
    for threads in [2, 8] {
        let many = on(threads);
        assert!(many.doc == one.doc, "{threads} threads: another drawing");
        assert_eq!(many.report, one.report, "{threads} threads");
        assert_eq!(many.glue(PageSource::Page(0)), one.glue(PageSource::Page(0)), "{threads} threads");
    }
}
