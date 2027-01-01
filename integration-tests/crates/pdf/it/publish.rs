//! Publishing several pages as one PDF: the pages, their links, the contents list and the properties, read back with the shared reader.

use std::sync::Arc;

use craft_pdf::syntax::Pdf;
use craft_pdf::syntax::object::{Array, Dict, MaybeRef, Name, ObjectIdentifier, String as PdfString};
use diacraft_doc::{Document, ForeignData, Media, RawAttrs, RowKey};
use diacraft_pdf::{ExportError, LinkTo, Links, Properties, PublishOptions, PublishPage, Published, publish};
use diacraft_render::Renderer;
use diacraft_render::print::{MAX_PAGES_PER_JOB, Sheet, published_page, published_selection, published_view};
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};
use kurbo::Rect;

use crate::readback::read_page;
use crate::support::{base, geometry_of, page, rect, rect_rows, shape_at};

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// Where a link annotation goes.
#[derive(Clone, Debug, PartialEq)]
enum Goes {
    /// To a page of the file, by its place from 0.
    Page(usize),
    Address(String),
}

/// A link annotation: its box in the file's points (the origin at the page's lower left corner) and where it goes.
#[derive(Debug)]
struct Link {
    area: [f64; 4],
    to: Goes,
}

pub(crate) fn options() -> PublishOptions {
    PublishOptions { contents: "Drawing1".to_owned(), compress: false, ..PublishOptions::default() }
}

fn named(sheet: Sheet, name: &str) -> PublishPage {
    PublishPage { sheet, name: name.to_owned() }
}

/// The pages `ids` of `doc` as they are published whole, named "Page-<id>".
pub(crate) fn whole(doc: &Document, ids: &[u32]) -> Vec<PublishPage> {
    ids.iter().map(|&id| named(published_page(doc, id, true).expect("a sheet"), &format!("Page-{id}"))).collect()
}

pub(crate) fn publishes(doc: &Document, pages: &[PublishPage], options: &PublishOptions) -> Published {
    publish(&mut Renderer::new(), doc, pages, options).expect("publishes")
}

pub(crate) fn open(bytes: &[u8]) -> Pdf {
    craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens")
}

fn page_size(bytes: &[u8], n: usize) -> (f64, f64) {
    read_page(bytes, n).size
}

/// The place of the page a destination goes to.
fn page_of(pdf: &Pdf, destination: &Array<'_>) -> usize {
    let Some(MaybeRef::Ref(to)) = destination.raw_iter().next() else { panic!("a destination starts with its page") };
    let id = ObjectIdentifier::from(to);
    pdf.pages().iter().position(|p| p.raw().obj_id() == Some(id)).expect("a page of the file")
}

fn text_of(value: PdfString<'_>) -> String {
    String::from_utf8_lossy(value.as_bytes()).into_owned()
}

/// The link annotations of page `n`, in the order the file holds them, which is the order they lie in: a later one over an earlier one.
fn links_on(bytes: &[u8], n: usize) -> Vec<Link> {
    let pdf = open(bytes);
    let Some(annotations) = pdf.pages()[n].raw().get::<Array<'_>>(b"Annots") else { return Vec::new() };
    annotations
        .iter::<Dict<'_>>()
        .map(|a| {
            assert_eq!(a.get::<Name<'_>>(b"Subtype").as_deref(), Some(&b"Link"[..]));
            let rect: Vec<f64> = a.get::<Array<'_>>(b"Rect").expect("a box").iter::<f64>().collect();
            let to = match a.get::<Dict<'_>>(b"A") {
                Some(action) => Goes::Address(text_of(action.get::<PdfString<'_>>(b"URI").expect("an address"))),
                None => Goes::Page(page_of(&pdf, &a.get::<Array<'_>>(b"Dest").expect("a destination"))),
            };
            Link { area: [rect[0], rect[1], rect[2], rect[3]], to }
        })
        .collect()
}

/// The box of the only link of page `n` that goes `to`.
fn box_of(bytes: &[u8], n: usize, to: &Goes) -> [f64; 4] {
    let found: Vec<[f64; 4]> = links_on(bytes, n).into_iter().filter(|l| &l.to == to).map(|l| l.area).collect();
    assert_eq!(found.len(), 1, "one link to {to:?}: {found:?}");
    found[0]
}

/// Whether two boxes are the same within a point.
fn about(a: [f64; 4], b: [f64; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0)
}

fn address(word: &str) -> LinkTo {
    LinkTo::Address(format!("https://example.com/{word}"))
}

fn went(word: &str) -> Goes {
    Goes::Address(format!("https://example.com/{word}"))
}

fn words(id: u32, x: f64, y: f64, text: &str) -> ShapeBuilder {
    rect(id, x, y, 2.0, 1.0).text(text)
}

/// Three pages of Letter paper, the second landscape: a rectangle "one" and a rectangle "web" on the first, "two" and "three" on the others.
pub(crate) fn three_pages() -> Document {
    base()
        .page(1, page(8.5, 11.0).shape(words(1, 3.0, 8.0, "one")).shape(words(2, 3.0, 5.0, "web")))
        .page(2, page(11.0, 8.5).shape(words(3, 3.0, 3.0, "two")))
        .page(3, page(8.5, 11.0).shape(words(4, 3.0, 3.0, "three")))
        .build()
}

fn three_page_links() -> Links {
    Links::from([((1, 1), LinkTo::Page(3)), ((1, 2), LinkTo::Address("https://example.com".to_owned()))])
}

/// The catalog's first outline entry.
fn drawing_entry(pdf: &Pdf) -> Dict<'_> {
    let catalog: Dict<'_> = pdf.xref().get(pdf.xref().root_id()).expect("a catalog");
    let outlines = catalog.get::<Dict<'_>>(b"Outlines").expect("a contents list");
    outlines.get::<Dict<'_>>(b"First").expect("an entry")
}

/// An outline entry's title and the page it goes to.
fn entry(pdf: &Pdf, item: &Dict<'_>) -> (String, usize) {
    let title = text_of(item.get::<PdfString<'_>>(b"Title").expect("a title"));
    (title, page_of(pdf, &item.get::<Array<'_>>(b"Dest").expect("a destination")))
}

#[test]
fn each_page_is_as_large_as_its_page_and_the_pages_are_in_order() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[1, 2, 3]), &options());
    assert_eq!(out.pages, 3);
    assert_eq!(open(&out.bytes).pages().len(), 3);
    assert_eq!(page_size(&out.bytes, 0), (612.0, 792.0));
    assert_eq!(page_size(&out.bytes, 1), (792.0, 612.0));
    assert_eq!(page_size(&out.bytes, 2), (612.0, 792.0));
    assert_eq!(read_page(&out.bytes, 0).text(), "oneweb");
    assert_eq!(read_page(&out.bytes, 1).text(), "two");
    assert_eq!(read_page(&out.bytes, 2).text(), "three");
    assert!(out.skipped.is_empty(), "{:?}", out.skipped);
}

#[test]
fn the_contents_list_is_the_drawing_with_a_line_for_each_page() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[1, 2, 3]), &options());
    let pdf = open(&out.bytes);
    let drawing = drawing_entry(&pdf);
    assert_eq!(entry(&pdf, &drawing), ("Drawing1".to_owned(), 0));
    assert!(drawing.get::<i32>(b"Count").is_some_and(|count| count > 0), "the entry is open");
    assert!(drawing.get::<Dict<'_>>(b"Next").is_none(), "one entry");
    let mut lines = Vec::new();
    let mut next = drawing.get::<Dict<'_>>(b"First");
    while let Some(line) = next {
        lines.push(entry(&pdf, &line));
        next = line.get::<Dict<'_>>(b"Next");
    }
    let expected = [("Page-1".to_owned(), 0), ("Page-2".to_owned(), 1), ("Page-3".to_owned(), 2)];
    assert_eq!(lines, expected);
}

#[test]
fn a_link_lies_over_its_shape_and_goes_where_it_says() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[1, 2, 3]), &PublishOptions { links: three_page_links(), ..options() });
    assert_eq!((out.links_written, out.links_left_out), (2, 0));
    let one = box_of(&out.bytes, 0, &Goes::Page(2));
    assert!(about(one, [216.0, 576.0, 360.0, 648.0]), "{one:?}");
    let web = box_of(&out.bytes, 0, &Goes::Address("https://example.com".to_owned()));
    assert!(about(web, [216.0, 360.0, 360.0, 432.0]), "{web:?}");
    assert_eq!(links_on(&out.bytes, 0).len(), 2);
    assert!(links_on(&out.bytes, 1).is_empty() && links_on(&out.bytes, 2).is_empty());
}

#[test]
fn a_link_that_cannot_be_written_is_counted_and_not_written() {
    let boxes = (1..=4).map(|id| rect(id, 1.0, f64::from(id) * 0.8, 1.0, 0.5));
    let doc = base().page(1, boxes.fold(page(4.0, 4.0), PageBuilder::shape)).build();
    let links = Links::from([
        ((1, 1), LinkTo::Page(99)),
        ((1, 2), LinkTo::Address("file:///etc/passwd".to_owned())),
        ((1, 3), LinkTo::Address("javascript:alert(1)".to_owned())),
        ((1, 4), LinkTo::Refused),
    ]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    assert_eq!((out.links_written, out.links_left_out), (0, 4));
    assert!(links_on(&out.bytes, 0).is_empty());
}

#[test]
fn a_link_to_a_page_left_out_of_the_file_is_not_written() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[1, 2]), &PublishOptions { links: three_page_links(), ..options() });
    assert_eq!((out.links_written, out.links_left_out), (1, 1));
    assert_eq!(links_on(&out.bytes, 0).len(), 1);
}

/// Sets the layer at `row` of a page: what its Visible and its Print cells say.
fn layer(p: PageBuilder, row: u32, visible: &str, print: &str) -> PageBuilder {
    let cells = [("Name", format!("layer{row}")), ("NameUniv", format!("layer{row}")), ("Visible", visible.to_owned()), ("Print", print.to_owned())];
    cells.iter().fold(p, |p, (name, value)| p.row_cell("Layer", None, RowKey::Ix(row), name, value))
}

#[test]
fn a_layer_is_in_the_file_by_its_print_cell_and_not_by_its_visible_cell() {
    let hidden = rect(1, 0.5, 0.5, 1.0, 1.0).cell("LayerMember", "0").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let unprinted = rect(2, 2.0, 0.5, 1.0, 1.0).cell("LayerMember", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    let p = layer(layer(page(4.0, 4.0), 0, "0", "1"), 1, "1", "0");
    let doc = base().page(1, p.shape(hidden).shape(unprinted)).build();
    let links = Links::from([((1, 1), address("hidden")), ((1, 2), address("unprinted"))]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    let seen = read_page(&out.bytes, 0);
    assert_eq!(seen.with_colour(RED).len(), 1, "Visible off and Print on is drawn");
    assert!(seen.with_colour(BLUE).is_empty(), "Visible on and Print off is not");
    assert_eq!(links_on(&out.bytes, 0).iter().map(|l| l.to.clone()).collect::<Vec<_>>(), [went("hidden")]);
}

/// A page with a blue band across its background page and a red box of its own.
fn banded() -> Document {
    let band = rect(1, 0.0, 3.0, 4.0, 1.0).cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    let own = rect(2, 1.0, 1.0, 1.0, 1.0).cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    base().page(1, page(4.0, 4.0).back_page(2).shape(own)).page(2, page(4.0, 4.0).background().shape(band)).build()
}

#[test]
fn without_the_background_the_band_is_gone() {
    let doc = banded();
    let with = publishes(&doc, &[named(published_page(&doc, 1, true).unwrap(), "Page-1")], &options());
    assert_eq!(read_page(&with.bytes, 0).with_colour(BLUE).len(), 1);
    let without = publishes(&doc, &[named(published_page(&doc, 1, false).unwrap(), "Page-1")], &options());
    let seen = read_page(&without.bytes, 0);
    assert!(seen.with_colour(BLUE).is_empty(), "the band is gone");
    assert_eq!(seen.with_colour(RED).len(), 1, "the page's own shape stays");
    assert_eq!(page_size(&without.bytes, 0), (288.0, 288.0));
}

#[test]
fn a_view_is_one_page_as_large_as_the_part_in_view() {
    let doc = three_pages();
    // 232.32 by 106.92 points, its lower left corner at (3, 8) inches.
    let view = Rect::new(3.0, 8.0, 3.0 + 232.32 / 72.0, 8.0 + 106.92 / 72.0);
    let sheet = published_view(&doc, 1, view, true).expect("a view");
    let links = Links::from([((1, 1), address("one")), ((1, 2), address("web"))]);
    let out = publishes(&doc, &[named(sheet, "Page-1")], &PublishOptions { links, ..options() });
    assert_eq!(out.pages, 1);
    let (w, h) = page_size(&out.bytes, 0);
    assert!((w - 232.32).abs() < 0.01 && (h - 106.92).abs() < 0.01, "{w} by {h}");
    assert_eq!(read_page(&out.bytes, 0).text(), "one", "only what is in view");
    // The shape is 2 by 1 inches from the view's lower left corner.
    let one = box_of(&out.bytes, 0, &went("one"));
    assert!(about(one, [0.0, 0.0, 144.0, 72.0]), "{one:?}");
    assert_eq!(links_on(&out.bytes, 0).len(), 1, "\"web\" is out of view");
}

#[test]
fn a_selection_is_a_page_of_the_pages_size_holding_the_chosen_shapes() {
    let doc = three_pages();
    let sheet = published_selection(&doc, 1, &[1]).expect("a selection");
    let out = publishes(&doc, &[named(sheet, "Page-1")], &options());
    assert_eq!(page_size(&out.bytes, 0), (612.0, 792.0));
    assert_eq!(read_page(&out.bytes, 0).text(), "one");
}

fn properties() -> Properties {
    Properties { title: "T99".to_owned(), subject: "S99".to_owned(), keywords: "k99".to_owned(), author: "A. Writer".to_owned() }
}

/// The XMP packet of the file.
pub(crate) fn xmp(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let from = text.find("<x:xmpmeta").expect("an XMP packet");
    let to = text[from..].find("</x:xmpmeta>").expect("its end") + from;
    text[from..to].to_owned()
}

/// What stands between the tags of `element`; `None` when there is none.
pub(crate) fn element<'a>(xml: &'a str, element: &str) -> Option<&'a str> {
    let from = xml.find(&format!("<{element}>"))?;
    let to = xml[from..].find(&format!("</{element}>"))? + from;
    Some(&xml[from..to])
}

#[test]
fn the_properties_are_in_the_information_dictionary_and_in_the_xmp() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { properties: Some(properties()), ..options() });
    let pdf = open(&out.bytes);
    let information = pdf.metadata();
    assert_eq!(information.title.as_deref(), Some(&b"T99"[..]));
    assert_eq!(information.subject.as_deref(), Some(&b"S99"[..]));
    assert_eq!(information.keywords.as_deref(), Some(&b"k99"[..]));
    assert_eq!(information.author.as_deref(), Some(&b"A. Writer"[..]));
    assert_eq!(information.creator.as_deref(), Some(&b"DiaCraft"[..]));
    assert_eq!(information.producer.as_deref(), Some(&b"DiaCraft"[..]));
    assert!(information.creation_date.is_none() && information.modification_date.is_none(), "no date");
    let xml = xmp(&out.bytes);
    for (name, value) in [("dc:title", "T99"), ("dc:description", "S99"), ("pdf:Keywords", "k99"), ("dc:creator", "A. Writer")] {
        assert!(element(&xml, name).is_some_and(|held| held.contains(value)), "{name} holds {value}: {xml}");
    }
}

#[test]
fn keywords_are_one_text_as_typed() {
    let doc = three_pages();
    let typed = Properties { keywords: "one, two;three".to_owned(), ..Properties::default() };
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { properties: Some(typed), ..options() });
    assert_eq!(open(&out.bytes).metadata().keywords.as_deref(), Some(&b"one, two;three"[..]));
}

#[test]
fn without_properties_the_file_holds_none_of_the_four() {
    let doc = three_pages();
    let blank = Properties { title: "  ".to_owned(), ..Properties::default() };
    for properties in [None, Some(blank)] {
        let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { properties, ..options() });
        let pdf = open(&out.bytes);
        let information = pdf.metadata();
        assert!(information.title.is_none() && information.subject.is_none(), "{information:?}");
        assert!(information.keywords.is_none() && information.author.is_none(), "{information:?}");
        let xml = xmp(&out.bytes);
        for name in ["dc:title", "dc:description", "pdf:Keywords", "dc:creator"] {
            assert!(element(&xml, name).is_none(), "{name}: {xml}");
        }
    }
}

/// Forty pages of a few boxes each.
fn forty_pages() -> Document {
    let mut doc = base();
    for id in 1..=40 {
        let boxes = (1..=4).map(|n| rect(n, 0.25, f64::from(n) * 0.75, 1.0, 0.5));
        doc = doc.page(id, boxes.fold(page(4.0, 4.0), PageBuilder::shape));
    }
    doc.build()
}

#[test]
fn past_the_most_bytes_it_fails_in_words_that_name_the_page_and_gives_nothing() {
    let doc = forty_pages();
    let ids: Vec<u32> = (1..=40).collect();
    let pages = whole(&doc, &ids);
    let options = PublishOptions { max_bytes: 20_000, ..options() };
    let Err(ExportError::TooLarge(words)) = publish(&mut Renderer::new(), &doc, &pages, &options) else {
        panic!("forty pages past 20 kilobytes are refused");
    };
    assert!(words.contains("20 kilobytes") && words.contains(" of 40 (Page-"), "{words}");
}

#[test]
fn the_same_drawing_gives_the_same_bytes() {
    let doc = three_pages();
    let pages = whole(&doc, &[1, 2, 3]);
    let options = PublishOptions { links: three_page_links(), properties: Some(properties()), compress: true, ..options() };
    assert!(publishes(&doc, &pages, &options).bytes == publishes(&doc, &pages, &options).bytes);
}

/// A picture shape at (1, 1), 2 by 2, whose picture is twice as wide and cut to the shape.
fn cropped_picture(id: u32) -> ShapeBuilder {
    let mut png_bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut png_bytes, 2, 2);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().expect("a header").write_image_data(&[200; 12]).expect("the pixels");
    let data = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        picture: Some(Arc::new(Media { part: Arc::from("/media/image1"), content_type: Arc::from("image/png"), bytes: Arc::from(png_bytes) })),
        ..ForeignData::default()
    };
    geometry_of(shape_at(id, 1.0, 1.0, 2.0, 2.0), rect_rows(2.0, 2.0))
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .cell("ImgOffsetX", "-1")
        .cell("ImgOffsetY", "0")
        .cell("ImgWidth", "4")
        .cell("ImgHeight", "2")
        .foreign(data)
}

#[test]
fn the_box_of_a_link_is_cut_by_a_clip_turns_with_a_group_and_ends_at_the_page() {
    // A group turned a quarter turn about its lower left corner at (5, 3): 2 by 1 becomes 1 wide, from x 4 to 5, and 2 high.
    let turned = shape_at(2, 5.0, 3.0, 2.0, 1.0).group().cell("Angle", &std::f64::consts::FRAC_PI_2.to_string()).child(rect(3, 0.0, 0.0, 2.0, 1.0));
    let off_page = rect(4, -1.0, 6.0, 2.0, 1.0);
    let doc = base().page(1, page(8.0, 8.0).shape(cropped_picture(1)).shape(turned).shape(off_page)).build();
    let links = Links::from([((1, 1), address("picture")), ((1, 2), address("turned")), ((1, 4), address("off"))]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    assert_eq!((out.links_written, out.links_left_out), (3, 0));
    let picture = box_of(&out.bytes, 0, &went("picture"));
    assert!(about(picture, [72.0, 72.0, 216.0, 216.0]), "the picture's box is the shape's: {picture:?}");
    let turned = box_of(&out.bytes, 0, &went("turned"));
    assert!(about(turned, [288.0, 216.0, 360.0, 360.0]), "{turned:?}");
    let off = box_of(&out.bytes, 0, &went("off"));
    assert!(about(off, [0.0, 432.0, 72.0, 504.0]), "{off:?}");
}

#[test]
fn a_shape_that_is_words_alone_has_a_box_over_its_words() {
    let label = words(1, 1.0, 1.0, "read me").cell("FillPattern", "0").cell("LinePattern", "0");
    let doc = base().page(1, page(4.0, 4.0).shape(label)).build();
    let links = Links::from([((1, 1), address("words"))]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    assert_eq!((out.links_written, out.links_left_out), (1, 0));
    let [x0, y0, x1, y1] = box_of(&out.bytes, 0, &went("words"));
    // Inside the shape's frame, points 72 to 216 across and 72 to 144 up, and about the word at its middle.
    assert!(x0 > 72.0 && x1 < 216.0 && y0 > 72.0 && y1 < 144.0, "{:?}", [x0, y0, x1, y1]);
    assert!(x0 < 144.0 && x1 > 144.0 && y0 < 108.0 && y1 > 108.0, "{:?}", [x0, y0, x1, y1]);
}

#[test]
fn a_members_link_lies_over_its_groups() {
    let group = shape_at(1, 1.0, 1.0, 2.0, 2.0).group().child(rect(2, 0.0, 0.0, 1.0, 1.0)).child(rect(3, 1.0, 1.0, 1.0, 1.0));
    let doc = base().page(1, page(4.0, 4.0).shape(group)).build();
    let links = Links::from([((1, 1), address("group")), ((1, 3), address("member"))]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    let found = links_on(&out.bytes, 0);
    assert_eq!(found.iter().map(|l| l.to.clone()).collect::<Vec<_>>(), [went("group"), went("member")], "a later one is on top");
    assert!(about(found[0].area, [72.0, 72.0, 216.0, 216.0]), "{:?}", found[0]);
    assert!(about(found[1].area, [144.0, 144.0, 216.0, 216.0]), "{:?}", found[1]);
}

#[test]
fn a_linked_shape_that_shows_nothing_is_counted() {
    let blank = rect(1, 1.0, 1.0, 1.0, 1.0).cell("FillPattern", "0").cell("LinePattern", "0");
    let doc = base().page(1, page(4.0, 4.0).shape(blank)).build();
    let links = Links::from([((1, 1), address("blank"))]);
    let out = publishes(&doc, &whole(&doc, &[1]), &PublishOptions { links, ..options() });
    assert_eq!((out.links_written, out.links_left_out), (0, 1));
}

#[test]
fn a_file_of_no_pages_or_of_too_many_is_refused_in_words() {
    let doc = three_pages();
    let refused = |pages: &[PublishPage]| publish(&mut Renderer::new(), &doc, pages, &options()).expect_err("refused").to_string();
    assert!(refused(&[]).contains("there are no pages to publish"), "{}", refused(&[]));
    let one = whole(&doc, &[1]).remove(0);
    let many = vec![one; MAX_PAGES_PER_JOB + 1];
    assert!(refused(&many).contains("past the"), "{}", refused(&many));
}
