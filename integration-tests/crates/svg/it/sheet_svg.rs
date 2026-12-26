//! One sheet of a picture as an inline `<svg>`: the part of a page a report shows, its shapes' links, colour and greys, and the
//! room it may take.

use std::sync::Arc;

use diacraft_doc::{Document, RowKey};
use diacraft_opc::xml::{El, parse};
use diacraft_render::Renderer;
use diacraft_render::print::{PrintColor, Sheet};
use diacraft_svg::{ExportError, HtmlLinks, PageLink, SheetSvg, sheet_svg};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::Rect;

use crate::support::*;

/// The part of the page from (0.25, 0.25) to (3.75, 3.25).
const AREA: Rect = Rect::new(0.25, 0.25, 3.75, 3.25);

/// A label 0.3 inch high with no fill and no line, in a box 3 inches wide at `(x, y)`.
fn note(id: u32, x: f64, y: f64, words: &str) -> ShapeBuilder {
    rect(id, x, y, 3.0, 0.6)
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .text(words)
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.3")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#00AA00")
}

/// Two filled rectangles and a note on a page of 4 by 4 inches.
fn drawing() -> Document {
    one_page(vec![
        rect(1, 0.5, 0.5, 1.0, 1.0).cell("FillForegnd", "#FF0000"),
        rect(2, 2.0, 0.5, 1.0, 1.0).cell("FillForegnd", "#0000FF"),
        note(3, 0.5, 2.5, "NOTEWORD"),
    ])
}

fn picture(renderer: &mut Renderer, doc: &Document, shapes: Option<&[u32]>, links: HtmlLinks, room: usize) -> Result<SheetSvg, ExportError> {
    let sheet = Sheet::picture(1, AREA, shapes.map(Arc::from));
    sheet_svg(renderer, doc, &sheet, &Arc::new(links), ("Orders", "The page"), room)
}

fn root(made: &SheetSvg) -> El {
    parse(made.svg.as_bytes()).expect("a well-formed SVG element")
}

fn link(href: &str) -> PageLink {
    PageLink { href: href.to_owned(), title: String::new(), new_window: false }
}

#[test]
fn a_picture_is_as_large_as_the_part_of_the_page_it_shows() {
    let made = picture(&mut Renderer::new(), &drawing(), None, HtmlLinks::new(), usize::MAX).unwrap();
    let root = root(&made);
    assert!(root.is("svg"), "the element alone, with no declaration: {}", made.svg);
    assert!(!made.svg.starts_with("<?xml"), "{}", made.svg);
    let size = |name: &str| attr(&root, name).parse::<f64>().unwrap();
    assert!(close(size("width"), 3.5 * 96.0) && close(size("height"), 3.0 * 96.0), "{} by {}", size("width"), size("height"));
    assert!(named(&root, "clipPath").len() == 1, "drawn only inside the part: {}", made.svg);
    assert!(made.svg.contains("NOTEWORD"), "{}", made.svg);
    assert_eq!(named(&root, "title").first().map(|title| title.text()), Some("Orders".to_owned()));
}

#[test]
fn only_the_listed_shapes_are_in_the_picture() {
    let made = picture(&mut Renderer::new(), &drawing(), Some(&[1, 2]), HtmlLinks::new(), usize::MAX).unwrap();
    assert!(!made.svg.contains("NOTEWORD"), "the note is left out: {}", made.svg);
    assert!(made.svg.contains("#ff0000") && made.svg.contains("#0000ff"), "the two rectangles stay: {}", made.svg);
}

#[test]
fn a_link_of_a_shape_wraps_its_drawing() {
    let mut links = HtmlLinks::new();
    links.set_link(1, 1, link("#r-1-1"));
    let made = picture(&mut Renderer::new(), &drawing(), None, links, usize::MAX).unwrap();
    let root = root(&made);
    let found = named(&root, "a");
    assert_eq!(found.len(), 1, "{}", made.svg);
    assert_eq!(found[0].attr("href"), Some("#r-1-1"));
    let filled: Vec<&str> = named(found[0], "path").iter().filter_map(|path| path.attr("fill")).filter(|fill| *fill != "none").collect();
    assert_eq!(filled, ["#ff0000"], "the link holds the first rectangle and nothing else");
    assert!(made.dropped.is_empty());
}

#[test]
fn a_picture_in_greys_keeps_no_colour_of_the_drawing() {
    let mut renderer = Renderer::new();
    renderer.set_print_color(PrintColor::Grayscale);
    let made = picture(&mut renderer, &drawing(), None, HtmlLinks::new(), usize::MAX).unwrap();
    for colour in ["#ff0000", "#0000ff", "#00aa00"] {
        assert!(!made.svg.contains(colour), "{colour} in {}", made.svg);
    }
    assert!(made.svg.contains("NOTEWORD") && made.svg.contains("<path"), "and the drawing is there: {}", made.svg);
}

#[test]
fn every_id_of_the_picture_carries_the_pages_prefix() {
    let made = picture(&mut Renderer::new(), &drawing(), None, HtmlLinks::new(), usize::MAX).unwrap();
    let root = root(&made);
    let ids: Vec<&str> = all(&root).iter().filter_map(|element| element.attr("id")).collect();
    assert!(!ids.is_empty(), "the clip has an id: {}", made.svg);
    assert!(ids.iter().all(|id| id.starts_with("p1-")), "{ids:?}");
}

#[test]
fn a_picture_that_passes_its_room_fails_in_words() {
    let shapes = (1..=20).map(|id| rect(id, 0.5, 0.5, 1.0, 1.0)).collect();
    let refused = picture(&mut Renderer::new(), &one_page(shapes), None, HtmlLinks::new(), 1_000).unwrap_err();
    assert!(matches!(refused, ExportError::TooLarge(_)), "{refused:?}");
    assert!(refused.to_string().contains("1000 bytes"), "{refused}");
}

#[test]
fn a_page_that_is_not_there_is_refused_in_words() {
    let sheet = Sheet::picture(7, AREA, None);
    let refused = sheet_svg(&mut Renderer::new(), &drawing(), &sheet, &Arc::new(HtmlLinks::new()), ("", ""), usize::MAX).unwrap_err();
    assert_eq!(refused, ExportError::NoSuchPage(7));
}
