//! A drawing written as one web page (and the vectors that belong to the writer).
//! The engine's half (which addresses are links, which rows are shape data) has its own tests; here the caller gives the links and the rows, and every assertion is a value read back
//! from the file: the page as text for what is HTML, and each inline `<svg>` with the strict parser of `opc`, which knows nothing of the writer.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, RowKey};
use diacraft_opc::xml::El;
use diacraft_render::Renderer;
use diacraft_render::export::export_limits;
use diacraft_report::{Block, Cell, Column, Run, Table, TextKind};
use diacraft_svg::{
    CONTENT_POLICY, DataRow, DataValue, ExportError, HtmlLinks, HtmlOptions, HtmlPage, PageLink, SvgOptions, TextMode, export_html, export_page,
};
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};

use crate::support::*;

/// The `<path>` elements of `root` filled with `fill`.
fn filled<'a>(root: &'a El, fill: &str) -> Vec<&'a El> {
    named(root, "path").into_iter().filter(|p| p.attr("fill") == Some(fill)).collect()
}

fn user(shape: ShapeBuilder, row: &str, text: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name(row), "Value", text)
}

/// A label 0.3 inch high, drawn with no fill and no line, in the block of the rectangle at `(x, y)`.
fn label(id: u32, x: f64, y: f64, text: &str) -> ShapeBuilder {
    rect(id, x, y, 3.0, 1.0)
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .text(text)
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.3")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#00AA00")
}

fn gradient(shape: ShapeBuilder) -> ShapeBuilder {
    shape
        .cell("LinePattern", "0")
        .cell("FillGradientEnabled", "1")
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopColor", "#000000")
        .row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopColor", "#C80064")
        .row_cell("FillGradient", None, RowKey::Ix(1), "GradientStopPosition", "1")
}

/// Fixture H of the spec, with the shapes the writer needs: background page 9 (a grey square), "Ground" (ID 1) with shapes 5, 6 and 7, and "First" (ID 2) with shape 3.
fn fixture() -> Document {
    let bg = page(4.0, 4.0).name("BG").background().shape(rect(1, 0.2, 0.2, 0.5, 0.5).cell("FillForegnd", "#C0C0C0"));
    let ground: PageBuilder = page(4.0, 4.0)
        .name("Ground")
        .back_page(9)
        .shape(user(label(5, 0.5, 2.5, "Kitchen & Bath"), "visAltText", "Room A"))
        .shape(rect(6, 0.5, 0.5, 1.0, 1.0).named("Circle", "Circle"))
        .shape(rect(7, 2.0, 0.5, 1.0, 1.0).named("Triangle", "Triangle"));
    let first: PageBuilder = page(4.0, 4.0).name("First").back_page(9).shape(label(3, 0.5, 2.5, "<b>Hi</b>"));
    base().page(9, bg).page(1, ground).page(2, first).build()
}

fn pages() -> Vec<HtmlPage> {
    vec![HtmlPage { id: 1, name: "Ground".to_owned(), data: Vec::new() }, HtmlPage { id: 2, name: "First".to_owned(), data: Vec::new() }]
}

fn web(url: &str) -> PageLink {
    PageLink { href: url.to_owned(), title: String::new(), new_window: false }
}

fn options() -> HtmlOptions {
    HtmlOptions { title: "plan".to_owned(), ..HtmlOptions::default() }
}

/// The links of fixture H: the rectangle to a web address, the triangle to the page "First".
fn links_of_h() -> HtmlLinks {
    let mut links = HtmlLinks::new();
    links.set_link(1, 5, web("https://example.org/a?b=1&c=2"));
    links.set_link(1, 7, web("#page-2"));
    links
}

fn written(doc: &Document, pages: &[HtmlPage], links: HtmlLinks, options: &HtmlOptions) -> String {
    let made = export_html(&mut Renderer::new(), doc, pages, &Arc::new(links), options, export_limits()).expect("exports");
    String::from_utf8(made.bytes).expect("UTF-8")
}

/// The values of every attribute called `name` in the page, in order (every attribute the writer makes is in double quotes).
fn values_of(html: &str, name: &str) -> Vec<String> {
    let needle = format!(" {name}=\"");
    html.match_indices(&needle)
        .filter_map(|(at, _)| {
            let rest = html.get(at + needle.len()..)?;
            Some(rest.get(..rest.find('"')?)?.to_owned())
        })
        .collect()
}

/// The `<svg>` elements of the page, each read as XML.
fn svgs(html: &str) -> Vec<El> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = html.get(from..).and_then(|rest| rest.find("<svg ")).map(|at| at + from) {
        let end = html.get(start..).and_then(|rest| rest.find("</svg>")).map(|at| at + start + "</svg>".len()).expect("an svg ends");
        out.push(diacraft_opc::xml::parse(&html.as_bytes()[start..end]).expect("an inline svg is well-formed XML"));
        from = end;
    }
    out
}

/// Whether any tag of the page has an attribute whose name starts with `on`.
fn has_event_attribute(html: &str) -> bool {
    html.match_indices(" on").any(|(at, _)| {
        let name: String = html[at + 1..].chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        html[at + 1 + name.len()..].starts_with('=')
    })
}

/// One document, a content policy that fetches nothing, no script and none of the elements that load, and every address one the page may hold.
#[test]
fn the_page_holds_no_script_nothing_that_loads_and_the_policy_and_the_title() {
    let html = written(&fixture(), &pages(), links_of_h(), &options());
    assert!(html.starts_with("<!DOCTYPE html>\n"), "{}", &html[..40]);
    assert!(html.contains("<meta charset=\"utf-8\">"));
    assert!(html.contains(&format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CONTENT_POLICY}\">")));
    assert_eq!(CONTENT_POLICY, "default-src 'none'; img-src data:; style-src 'unsafe-inline'");
    assert!(html.contains("<title>plan</title>"), "the title");
    assert!(!html.starts_with('\u{feff}'), "no byte order mark");
    for forbidden in ["<script", "<iframe", "<object", "<embed", "<link", "<?xml", "javascript:"] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
    assert!(!has_event_attribute(&html), "no on... attribute");
    let addresses: Vec<String> = ["href", "src"].iter().flat_map(|name| values_of(&html, name)).collect();
    assert!(!addresses.is_empty());
    for address in &addresses {
        assert!(address.starts_with("data:image/png;base64,") || address.starts_with('#') || address.starts_with("https://"), "{address}");
    }
}

/// The heading, the list of pages, the sections in order each with its heading and one picture; the grey square of the background is in both pictures.
#[test]
fn the_pages_are_sections_in_order_after_a_list_of_links_with_the_background_behind_each() {
    let html = written(&fixture(), &pages(), HtmlLinks::new(), &options());
    assert!(html.contains("<h1>plan</h1>"));
    assert!(html.contains("<nav aria-label=\"Pages\">"));
    let nav = [("#page-1", "Ground"), ("#page-2", "First")];
    for (href, name) in nav {
        assert!(html.contains(&format!("<li><a href=\"{href}\">{name}</a></li>")), "{href}");
    }
    let (first, second) = (html.find("<section id=\"page-1\">").expect("section 1"), html.find("<section id=\"page-2\">").expect("section 2"));
    assert!(first < second);
    assert!(html.contains("<h2>Ground</h2>") && html.contains("<h2>First</h2>"));
    assert_eq!(html.matches("<section ").count(), 2);
    let pictures = svgs(&html);
    assert_eq!(pictures.len(), 2, "one picture for each page");
    for (i, picture) in pictures.iter().enumerate() {
        assert_eq!(picture.attr("role"), Some("img"));
        assert!(!filled(picture, "#c0c0c0").is_empty(), "the grey square of the background is in picture {i}");
    }
}

/// One page is a section and no list; the page's name is its heading and the title of its picture.
#[test]
fn one_page_has_no_list_of_pages() {
    let only = [HtmlPage { id: 2, name: "First".to_owned(), data: Vec::new() }];
    let html = written(&fixture(), &only, HtmlLinks::new(), &options());
    assert!(!html.contains("<nav"));
    assert_eq!(html.matches("<section ").count(), 1);
    let pictures = svgs(&html);
    assert_eq!(pictures[0].elements().next().map(El::text), Some("First".to_owned()), "the picture's own title is the page's name");
}

/// A closed "Shape data" element with a table of Shape, Label and Value; none without `details`, and none for a page with no rows.
#[test]
fn the_shape_data_is_a_closed_table_that_details_turns_off() {
    let rows = vec![
        DataRow { shape: "Room A".to_owned(), label: "Area".to_owned(), value: DataValue::Text("12 m²".to_owned()) },
        DataRow { shape: "Room <B>".to_owned(), label: "A & B".to_owned(), value: DataValue::Text("\"x\" 'y'".to_owned()) },
    ];
    let mut with = pages();
    with[0].data = rows;
    let html = written(&fixture(), &with, HtmlLinks::new(), &options());
    assert_eq!(html.matches("<details>").count(), 1, "one page has rows");
    assert!(html.contains("<summary>Shape data</summary>"));
    assert!(html.contains("<th scope=\"col\">Shape</th><th scope=\"col\">Label</th><th scope=\"col\">Value</th>"));
    assert!(html.contains("<tr><td>Room A</td><td>Area</td><td>12 m²</td></tr>"));
    assert!(html.contains("<tr><td>Room &lt;B&gt;</td><td>A &amp; B</td><td>&quot;x&quot; &apos;y&apos;</td></tr>"), "Escaped");
    let table_at = html.find("<details>").expect("a table");
    assert!(html[..table_at].contains("<section id=\"page-1\">") && !html[..table_at].contains("<section id=\"page-2\">"), "under its own page");
    assert!(!html.contains("<details open"), "closed");
    let without = written(&fixture(), &with, HtmlLinks::new(), &HtmlOptions { details: false, ..options() });
    assert!(!without.contains("<details"), "with details off there is none");
}

/// The shape's drawing is inside its link, the `&` of an address is written `&amp;`, a shape with no link has none, and a link to a page is an anchor.
#[test]
fn a_shape_with_a_link_is_drawn_inside_it_and_the_others_are_not() {
    let html = written(&fixture(), &pages(), links_of_h(), &options());
    assert!(
        html.contains("<a href=\"https://example.org/a?b=1&amp;c=2\" rel=\"noopener noreferrer\">"),
        "the web address, written again with its ampersand escaped"
    );
    assert!(html.contains("<a href=\"#page-2\" rel=\"noopener noreferrer\">"), "a link to a page of the file");
    assert!(!html.contains("target=\"_blank\""), "no window of its own was asked for");
    let pictures = svgs(&html);
    let anchors: Vec<&El> = named(&pictures[0], "a");
    assert_eq!(anchors.len(), 2, "the rectangle and the triangle of page 1");
    // The rectangle's group (its alt text title is `Room A`) is inside its link, with its drawing.
    let first = anchors[0];
    let group = first.elements().next().expect("the shape's group");
    assert!(group.is("g"), "{}", group.name);
    assert_eq!(group.elements().next().map(El::text), Some("Room A".to_owned()));
    assert!(named(first, "text").len() == 1, "the label is inside the link");
    assert!(named(&pictures[1], "a").is_empty(), "page 2 has no link");
    // The circle (shape 6) has a name and so a group, and no link.
    let circle =
        named(&pictures[0], "g").into_iter().find(|g| g.elements().next().is_some_and(|t| t.is("title") && t.text() == "Circle")).expect("circle");
    assert!(!anchors.iter().any(|a| named(a, "g").iter().any(|g| std::ptr::eq(*g, circle))), "the circle is in no link");
}

/// A link that asks for a window of its own, and one with a description.
#[test]
fn a_new_window_and_a_title_are_written_for_an_address_and_never_for_an_anchor() {
    let mut links = HtmlLinks::new();
    links.set_link(1, 5, PageLink { href: "https://example.org/".to_owned(), title: "The \"site\"".to_owned(), new_window: true });
    links.set_link(1, 7, PageLink { href: "#page-2".to_owned(), title: String::new(), new_window: true });
    let html = written(&fixture(), &pages(), links, &options());
    assert!(html.contains("<a href=\"https://example.org/\" rel=\"noopener noreferrer\" target=\"_blank\" title=\"The &quot;site&quot;\">"));
    assert!(html.contains("<a href=\"#page-2\" rel=\"noopener noreferrer\">"), "an anchor of the page opens in the page");
}

/// The writer's own last look. An address that is none of the schemes a click follows is not written, and the export says how many it left out.
#[test]
fn an_address_the_page_may_not_hold_is_drawn_plain_and_counted() {
    let mut links = HtmlLinks::new();
    links.set_link(1, 5, web("javascript:alert(1)"));
    links.set_link(1, 6, web("file:///etc/passwd"));
    links.set_link(1, 7, web("https://example.org/ok"));
    let made = export_html(&mut Renderer::new(), &fixture(), &pages(), &Arc::new(links), &options(), export_limits()).expect("exports");
    assert_eq!(made.dropped_links, 2);
    let html = String::from_utf8(made.bytes).expect("UTF-8");
    assert!(!html.contains("javascript:") && !html.contains("file:"));
    assert_eq!(html.matches("<a href=").count() - 2, 1, "the nav's two links aside, one link is written");
}

/// A background page that is a page of the file too: its shapes are drawn behind each page that uses it, and the id of a shape a link points at is written once, in the picture of the
/// background page itself. Catches an id that is in the file twice.
#[test]
fn a_background_page_that_is_exported_too_gives_an_anchor_its_id_once() {
    let mut links = HtmlLinks::new();
    links.set_link(1, 7, web("#shape-9-1"));
    links.add_anchor(9, 1);
    let pages = vec![HtmlPage { id: 9, name: "BG".to_owned(), data: Vec::new() }, HtmlPage { id: 1, name: "Ground".to_owned(), data: Vec::new() }];
    let html = written(&fixture(), &pages, links, &options());
    let ids = values_of(&html, "id");
    assert_eq!(ids.iter().filter(|id| id.as_str() == "shape-9-1").count(), 1, "{ids:?}");
    let pictures = svgs(&html);
    assert!(named(&pictures[0], "g").iter().any(|g| g.attr("id") == Some("shape-9-1")), "the background page's own picture holds it");
    assert!(named(&pictures[1], "g").iter().all(|g| g.attr("id") != Some("shape-9-1")), "the page that uses it does not");
}

/// A link that is left out is counted once, however many pictures draw its shape: a shape of a background page is drawn again behind each page that uses the page.
/// Catches a count of refused links that grows with the pictures.
#[test]
fn a_link_left_out_of_a_background_page_is_counted_once() {
    let group = rect(10, 0.5, 0.5, 2.0, 1.0).group().child(rect(11, 0.6, 0.6, 0.5, 0.5));
    let bg = page(4.0, 4.0).name("BG").background().shape(group);
    let doc = base().page(9, bg).page(1, page(4.0, 4.0).name("Ground").back_page(9)).page(2, page(4.0, 4.0).name("First").back_page(9)).build();
    let mut links = HtmlLinks::new();
    links.set_link(9, 10, web("https://example.org/group"));
    links.set_link(9, 11, web("https://example.org/member"));
    let pages = [(9, "BG"), (1, "Ground"), (2, "First")].map(|(id, name)| HtmlPage { id, name: name.to_owned(), data: Vec::new() }).to_vec();
    let made = export_html(&mut Renderer::new(), &doc, &pages, &Arc::new(links), &options(), export_limits()).expect("exports");
    assert_eq!(made.dropped_links, 1, "the member's link, once");
}

/// A shape inside a linked group is not written with a link of its own: a link inside a link is not followed, so it is left out and counted with the others that are not written.
/// Catches a member's `<a>` inside the group's `<a>`.
#[test]
fn a_link_inside_a_linked_group_is_left_out_and_counted() {
    let group = rect(10, 0.5, 0.5, 2.0, 1.0).group().child(rect(11, 0.6, 0.6, 0.5, 0.5)).child(rect(12, 1.5, 0.6, 0.5, 0.5));
    let doc = base().page(1, page(4.0, 4.0).name("Ground").shape(group).shape(rect(13, 3.0, 3.0, 0.5, 0.5))).build();
    let mut links = HtmlLinks::new();
    links.set_link(1, 10, web("https://example.org/group"));
    links.set_link(1, 11, web("https://example.org/member"));
    links.set_link(1, 13, web("https://example.org/alone"));
    let pages = vec![HtmlPage { id: 1, name: "Ground".to_owned(), data: Vec::new() }];
    let made = export_html(&mut Renderer::new(), &doc, &pages, &Arc::new(links), &options(), export_limits()).expect("exports");
    assert_eq!(made.dropped_links, 1, "the member's link is the one that is left out");
    let html = String::from_utf8(made.bytes).expect("UTF-8");
    assert!(html.contains("example.org/group") && html.contains("example.org/alone") && !html.contains("example.org/member"), "{html}");
    for anchor in named(&svgs(&html)[0], "a") {
        assert_eq!(named(anchor, "a").len(), 1, "no link holds another");
    }
}

/// A shape a link points at has its own group with an id of numbers only, so `#shape-<page>-<id>` leads to it.
#[test]
fn a_shape_a_link_points_at_has_a_group_with_a_numbered_id() {
    let mut links = HtmlLinks::new();
    links.set_link(1, 7, web("#shape-2-3"));
    links.add_anchor(2, 3);
    let html = written(&fixture(), &pages(), links, &options());
    assert!(html.contains("<a href=\"#shape-2-3\" rel=\"noopener noreferrer\">"));
    let ids = values_of(&html, "id");
    assert!(ids.contains(&"shape-2-3".to_owned()), "{ids:?}");
    assert_eq!(ids.iter().filter(|id| id.as_str() == "shape-2-3").count(), 1);
    // The shape of page 2 had no name and no alt text, so the group holds nothing but its drawing.
    let pictures = svgs(&html);
    let anchor = named(&pictures[1], "g").into_iter().find(|g| g.attr("id") == Some("shape-2-3")).expect("the anchor's group");
    assert!(anchor.elements().all(|e| !e.is("title") && !e.is("desc")));
}

/// A text from the drawing is escaped for its place and shows as it was typed, as selectable text unless the person asks for outlines.
#[test]
fn text_is_text_and_what_the_drawing_holds_is_escaped() {
    let html = written(&fixture(), &pages(), HtmlLinks::new(), &options());
    assert!(html.contains(">Kitchen &amp; Bath</text>"), "the label of page 1");
    assert!(html.contains(">&lt;b&gt;Hi&lt;/b&gt;</text>"), "the label of page 2 shows its markup as characters");
    assert!(!html.contains("<b>"), "no markup from the drawing reaches the file as markup");
    let pictures = svgs(&html);
    assert_eq!(named(&pictures[0], "text")[0].text(), "Kitchen & Bath");
    assert_eq!(named(&pictures[1], "text")[0].text(), "<b>Hi</b>");
    let outlines = written(&fixture(), &pages(), HtmlLinks::new(), &HtmlOptions { text: TextMode::AsOutlines, ..options() });
    assert!(!outlines.contains("<text"), "with outlines no text element is written");
}

/// A page name, a title and a language that hold markup are escaped, or left out, and never reach the file as markup.
#[test]
fn a_name_a_title_and_a_language_are_escaped_or_left_out() {
    let hostile = [HtmlPage { id: 1, name: "<script>alert(1)</script>".to_owned(), data: Vec::new() }];
    let html = written(
        &fixture(),
        &hostile,
        HtmlLinks::new(),
        &HtmlOptions { title: "</title><script>x</script>".to_owned(), lang: Some("en\"><script>".to_owned()), ..options() },
    );
    assert!(!html.contains("<script"), "{html}");
    assert!(html.contains("<title>&lt;/title&gt;&lt;script&gt;x&lt;/script&gt;</title>"));
    assert!(html.contains("<h2>&lt;script&gt;alert(1)&lt;/script&gt;</h2>"));
    assert!(html.contains("<html>\n"), "a language that is no tag is left out");
    let tagged = written(&fixture(), &pages(), HtmlLinks::new(), &HtmlOptions { lang: Some("pt-BR".to_owned()), ..options() });
    assert!(tagged.contains("<html lang=\"pt-BR\">"));
}

/// Every id of the file is unique, each page's definitions carry the page's prefix, and a `url(#…)` names its own page's definition.
#[test]
fn ids_are_unique_in_the_whole_file_and_each_picture_names_its_own() {
    let on_ground = gradient(rect(11, 0.5, 0.5, 1.0, 1.0));
    let on_first = gradient(rect(12, 0.5, 0.5, 1.0, 1.0));
    let doc = base().page(1, page(4.0, 4.0).name("Ground").shape(on_ground)).page(2, page(4.0, 4.0).name("First").shape(on_first)).build();
    let html = written(&doc, &pages(), HtmlLinks::new(), &options());
    assert!(!html.contains("<?xml"));
    let ids = values_of(&html, "id");
    let unique: HashSet<&String> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "no id twice: {ids:?}");
    let pictures = svgs(&html);
    for (picture, prefix) in pictures.iter().zip(["p1-", "p2-"]) {
        let gradients = named(picture, "linearGradient");
        assert_eq!(gradients.len(), 1);
        let id = attr(gradients[0], "id");
        assert!(id.starts_with(prefix), "{id}");
        let fills: Vec<&str> = all(picture).into_iter().filter_map(|e| e.attr("fill")).filter(|f| f.starts_with("url(")).collect();
        assert_eq!(fills, [format!("url(#{id})")], "the rectangle's fill names its own page's gradient");
    }
    let (a, b) = (attr(named(&pictures[0], "linearGradient")[0], "id"), attr(named(&pictures[1], "linearGradient")[0], "id"));
    assert_ne!(a, b);
}

/// An SVG file of its own is what it always was: its ids start at 1 with no prefix, and it opens with the XML declaration.
#[test]
fn an_svg_file_has_no_prefix_and_its_declaration() {
    let doc = base().page(1, page(4.0, 4.0).shape(gradient(rect(1, 0.5, 0.5, 1.0, 1.0)))).build();
    let out = export_page(&mut Renderer::new(), &doc, 1, &SvgOptions::default()).expect("exports");
    let text = String::from_utf8(out.bytes).expect("UTF-8");
    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink="));
    assert!(text.contains("<linearGradient id=\"g1\"") && text.contains("fill=\"url(#g1)\""), "{text}");
}

/// The whole file is held to its cap, and past it the export fails in words and gives no bytes.
#[test]
fn a_file_past_its_cap_is_an_error_in_words() {
    let made = export_html(
        &mut Renderer::new(),
        &fixture(),
        &pages(),
        &Arc::new(HtmlLinks::new()),
        &HtmlOptions { max_bytes: 3_000, ..options() },
        export_limits(),
    );
    match made {
        Err(ExportError::TooLarge(why)) => assert!(why.contains("3000"), "{why}"),
        other => panic!("expected TooLarge, got {other:?}"),
    }
    assert!(matches!(
        export_html(&mut Renderer::new(), &fixture(), &[], &Arc::new(HtmlLinks::new()), &options(), export_limits()),
        Err(ExportError::Encode(_))
    ));
    let missing = [HtmlPage { id: 77, name: "No".to_owned(), data: Vec::new() }];
    assert!(matches!(
        export_html(&mut Renderer::new(), &fixture(), &missing, &Arc::new(HtmlLinks::new()), &options(), export_limits()),
        Err(ExportError::NoSuchPage(77))
    ));
}

/// A data cell past the cap is cut where a character ends, and a link in a data row is a link only when its address is one the page may hold.
#[test]
fn a_long_cell_is_cut_and_a_link_row_is_a_link_only_for_an_address_the_page_holds() {
    let long = "é".repeat(diacraft_svg::MAX_CELL_CHARS + 50);
    let rows = vec![
        DataRow { shape: "S".to_owned(), label: "Long".to_owned(), value: DataValue::Text(long) },
        DataRow {
            shape: "S".to_owned(),
            label: "Link".to_owned(),
            value: DataValue::Link { text: "Site".to_owned(), href: "https://example.org/".to_owned(), new_window: true },
        },
        DataRow {
            shape: "S".to_owned(),
            label: "Link".to_owned(),
            value: DataValue::Link { text: "Bad".to_owned(), href: "javascript:x".to_owned(), new_window: false },
        },
    ];
    let mut with = pages();
    with[0].data = rows;
    let html = written(&fixture(), &with, HtmlLinks::new(), &options());
    let cell = html.split("<td>Long</td><td>").nth(1).and_then(|rest| rest.split("</td>").next()).expect("the long cell");
    assert_eq!(cell.chars().count(), diacraft_svg::MAX_CELL_CHARS + 1);
    assert!(cell.ends_with('…'));
    assert!(html.contains("<td><a href=\"https://example.org/\" rel=\"noopener noreferrer\" target=\"_blank\">Site</a></td>"));
    assert!(html.contains("<td>Bad</td>") && !html.contains("javascript"), "a link the page may not hold is shown as its text");
}

/// A marker is a link of its own after all the shapes of its page, beside the shape's link and never inside it, and it counts in the file's cap.
#[test]
fn a_marker_stands_after_the_shapes_beside_the_link_and_counts_in_the_cap() {
    let mut links = links_of_h();
    links.add_marker(1, 5, 2, "First", kurbo::Rect::new(0.5, 2.5, 3.5, 3.5));
    let html = written(&fixture(), &pages(), links.clone(), &options());
    let pictures = svgs(&html);
    let anchors = named(&pictures[0], "a");
    assert_eq!(anchors.len(), 3, "the two links of the fixture and the marker: {html}");
    let marker = anchors.iter().find(|a| a.attr("aria-label") == Some("Open page \"First\"")).expect("the marker");
    assert_eq!(marker.attr("href"), Some("#page-2"));
    assert!(marker.elements().all(|e| e.is("title") || e.is("rect") || e.is("path")), "the marker holds its title and figure alone");
    assert!(named(&pictures[1], "a").is_empty(), "the other page has none");
    let plain = written(&fixture(), &pages(), links_of_h(), &options());
    let cap = HtmlOptions { max_bytes: plain.len() + 50, ..options() };
    assert!(matches!(
        export_html(&mut Renderer::new(), &fixture(), &pages(), &Arc::new(links), &cap, export_limits()),
        Err(ExportError::TooLarge(_))
    ));
}

fn paragraph(text: &str) -> Block {
    Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain(text)] }
}

/// Page 1 with one row labelled "Documentation" whose value is `blocks`.
fn with_formatted(blocks: Vec<Block>) -> Vec<HtmlPage> {
    let mut pages = pages();
    pages[0].data = vec![DataRow { shape: "S".to_owned(), label: "Documentation".to_owned(), value: DataValue::Blocks(blocks) }];
    pages
}

/// A formatted value is written whole inside its cell, with its lists and tables escaped, and the page gets the few rules the cell needs.
#[test]
fn a_formatted_value_is_written_whole_in_its_cell() {
    let long = "x".repeat(diacraft_svg::MAX_CELL_CHARS + 500);
    let item = Block::Text { kind: TextKind::ListItem { level: 0, number: None }, runs: vec![Run::plain("<b>")] };
    let cell = |text: &str| Cell { runs: vec![Run::plain(text)] };
    let table = Table { columns: vec![Column::default()], header: vec![cell("h")], rows: vec![vec![cell("c")]], row_heads: false };
    let html = written(&fixture(), &with_formatted(vec![paragraph(&long), item, Block::Table(table)]), HtmlLinks::new(), &options());
    let expected = format!(
        "<td><p>{long}</p>\n<ul>\n<li>&lt;b&gt;</li>\n</ul>\n<table>\n<thead>\n<tr><th scope=\"col\">h</th></tr>\n</thead>\n<tbody>\n<tr><td>c</td></tr>\n</tbody>\n</table>\n</td></tr>"
    );
    assert!(html.contains(&expected), "{html}");
    assert!(html.contains("td table{width:auto") && html.contains("td ul,td ol{"), "{html}");
}

/// A file with no formatted value has the style it always had.
#[test]
fn the_rules_of_a_formatted_cell_are_written_only_when_a_value_is_formatted() {
    let mut with = pages();
    with[0].data = vec![DataRow { shape: "S".to_owned(), label: "L".to_owned(), value: DataValue::Text("v".to_owned()) }];
    let html = written(&fixture(), &with, HtmlLinks::new(), &options());
    assert!(!html.contains("td table") && !html.contains("td ul"), "{html}");
    let off = written(&fixture(), &with_formatted(vec![paragraph("v")]), HtmlLinks::new(), &HtmlOptions { details: false, ..options() });
    assert!(!off.contains("td table"), "with details off there is no table and no rule for one");
}

/// A formatted value is held to the file's cap too.
#[test]
fn a_formatted_value_past_the_cap_is_an_error_in_words() {
    let without = written(&fixture(), &pages(), HtmlLinks::new(), &options());
    let made = export_html(
        &mut Renderer::new(),
        &fixture(),
        &with_formatted(vec![paragraph(&"x".repeat(20_000))]),
        &Arc::new(HtmlLinks::new()),
        &HtmlOptions { max_bytes: without.len() + 5_000, ..options() },
        export_limits(),
    );
    assert!(matches!(made, Err(ExportError::TooLarge(_))), "{made:?}");
}
