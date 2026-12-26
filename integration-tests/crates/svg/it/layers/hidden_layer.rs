//! The shapes of a layer that is not visible, written into an SVG and not drawn: a
//! group marked `display="none"` in the place of each, when the writer is asked for it. A web page and a picture of a selection or of the
//! clipboard ask for no such thing.

use std::sync::Arc;

use diacraft_doc::{Document, RowKey};
use diacraft_opc::xml::El;
use diacraft_render::export::{Exported, export_limits, export_png};
use diacraft_render::{Renderer, SkipKind};
use diacraft_svg::read::{Limits, read};
use diacraft_svg::{HtmlLinks, HtmlOptions, HtmlPage, SvgOptions, export_html};
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};

use crate::support::*;

const RED: &str = "#ff0000";
const GREEN: &str = "#00ff00";
const BLUE: &str = "#0000ff";

/// A page of 4 by 4 inches with the layer 0 "hid", which is not visible and printed, and the layer 1 "seen".
fn layered(shapes: Vec<ShapeBuilder>) -> Document {
    let mut p: PageBuilder = page(4.0, 4.0)
        .row_cell("Layer", None, RowKey::Ix(0), "Name", "hid")
        .row_cell("Layer", None, RowKey::Ix(0), "Visible", "0")
        .row_cell("Layer", None, RowKey::Ix(0), "Print", "1")
        .row_cell("Layer", None, RowKey::Ix(1), "Name", "seen")
        .row_cell("Layer", None, RowKey::Ix(1), "Visible", "1");
    for shape in shapes {
        p = p.shape(shape);
    }
    base().page(1, p).build()
}

/// A shape painted one colour, line and all, so that a pixel of its colour is a pixel of it.
fn painted(shape: ShapeBuilder, colour: &str) -> ShapeBuilder {
    shape.cell("FillForegnd", colour).cell("LineColor", colour)
}

/// A circle 1 inch wide with its lower-left corner at `(x, y)`.
fn circle(id: u32, x: f64, y: f64) -> ShapeBuilder {
    geometry_of(shape_at(id, x, y, 1.0, 1.0), vec![("Ellipse", vec![("X", 0.5), ("Y", 0.5), ("A", 1.0), ("B", 0.5), ("C", 0.5), ("D", 1.0)])])
}

/// The drawing of R28: a rectangle of its own and a green circle on the layer "hid".
fn drawing_of_r28() -> Document {
    layered(vec![painted(rect(1, 0.25, 2.5, 2.0, 1.0), RED), painted(circle(2, 2.0, 0.5), GREEN).cell("LayerMember", "0")])
}

fn asking() -> SvgOptions {
    SvgOptions { hidden: true, ..SvgOptions::default() }
}

/// The groups that are not drawn.
fn hidden_groups(root: &El) -> Vec<&El> {
    named(root, "g").into_iter().filter(|g| g.attr("display") == Some("none")).collect()
}

/// The colours that fill the paths under `el`, in the order of the file.
fn fills(el: &El) -> Vec<&str> {
    named(el, "path").into_iter().filter_map(|p| p.attr("fill")).filter(|f| *f != "none" && *f != "#ffffff").collect()
}

/// Whether any pixel of the picture drawn from this file is mostly green.
fn draws_green(file: &[u8]) -> bool {
    let picture = read(file, &Limits::default()).expect("the file is read");
    let drawn = export_png(&mut Renderer::new(), &picture.document, picture.page, 96.0).expect("draws");
    let mut reader = png::Decoder::new(std::io::Cursor::new(drawn.bytes.as_slice())).read_info().expect("a PNG");
    let mut pixels = vec![0u8; reader.output_buffer_size().expect("a size")];
    let frame = reader.next_frame(&mut pixels).expect("pixels");
    let channels = frame.color_type.samples();
    pixels[..frame.buffer_size()].chunks_exact(channels).any(|p| p[1] > 200 && p[0] < 80 && p[2] < 80)
}

fn skipped(out: &Exported) -> usize {
    out.count(SkipKind::HiddenDropped)
}

#[test]
fn a_circle_on_a_hidden_layer_is_in_the_file_in_one_group_that_is_not_drawn() {
    let (out, root) = export(&drawing_of_r28(), &asking());
    let groups = hidden_groups(&root);
    assert_eq!(groups.len(), 1, "one group that is not drawn");
    assert_eq!(fills(groups[0]), [GREEN], "the circle is in it");
    assert_eq!(fills(&root), [RED, GREEN], "and nowhere else");
    assert_eq!(out.hidden_shapes, 1);
}

#[test]
fn the_picture_drawn_from_the_file_has_not_one_pixel_of_the_circle() {
    let out = export(&drawing_of_r28(), &asking()).0;
    assert!(!hidden_groups(&diacraft_opc::xml::parse(&out.bytes).expect("well-formed")).is_empty(), "the circle is in the file");
    assert!(!draws_green(&out.bytes), "and no pixel of it is drawn");
    // The control: with the layer visible the picture shows it.
    let shown = layered(vec![painted(circle(2, 2.0, 0.5), GREEN).cell("LayerMember", "1")]);
    assert!(draws_green(&export(&shown, &asking()).0.bytes), "a visible circle is drawn");
}

#[test]
fn a_shape_on_a_hidden_and_a_visible_layer_is_drawn_and_in_no_hidden_group() {
    let doc = layered(vec![painted(rect(1, 1.0, 1.0, 1.0, 1.0), GREEN).cell("LayerMember", "0;1")]);
    let (out, root) = export(&doc, &asking());
    assert_eq!(fills(&root), [GREEN]);
    assert!(hidden_groups(&root).is_empty());
    assert_eq!(out.hidden_shapes, 0);
}

#[test]
fn a_hidden_member_of_a_group_is_not_drawn_and_the_other_member_is() {
    let group = shape_at(3, 0.5, 0.5, 3.0, 1.5)
        .group()
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .child(painted(rect(1, 0.0, 0.0, 1.0, 1.0), RED))
        .child(painted(rect(2, 1.5, 0.0, 1.0, 1.0), GREEN).cell("LayerMember", "0"));
    let (out, root) = export(&layered(vec![group]), &asking());
    let groups = hidden_groups(&root);
    assert_eq!(groups.len(), 1);
    assert_eq!(fills(groups[0]), [GREEN]);
    assert_eq!(fills(&root), [RED, GREEN]);
    assert_eq!(out.hidden_shapes, 1);
}

#[test]
fn a_hidden_shape_keeps_its_place_in_the_order_of_the_shapes() {
    let doc = layered(vec![
        painted(rect(1, 0.25, 0.25, 1.0, 1.0), RED),
        painted(rect(2, 0.5, 0.5, 1.0, 1.0), GREEN).cell("LayerMember", "0"),
        painted(rect(3, 0.75, 0.75, 1.0, 1.0), BLUE),
    ]);
    let (_, root) = export(&doc, &asking());
    assert_eq!(fills(&root), [RED, GREEN, BLUE]);
    assert_eq!(hidden_groups(&root).len(), 1);
    assert_eq!(fills(hidden_groups(&root)[0]), [GREEN]);
}

#[test]
fn a_shape_hidden_by_more_than_its_layer_is_left_out() {
    let doc = layered(vec![
        painted(rect(1, 1.0, 1.0, 1.0, 1.0), GREEN).cell("LayerMember", "0"),
        geom_flag(painted(rect(2, 2.0, 2.0, 1.0, 1.0), BLUE).cell("LayerMember", "0"), "NoShow", "1"),
        painted(rect(3, 9.0, 9.0, 1.0, 1.0), RED).cell("LayerMember", "0"),
    ]);
    let (out, root) = export(&doc, &asking());
    assert_eq!(fills(&root), [GREEN], "the one with NoShow and the one off the page are not in the file");
    assert_eq!(hidden_groups(&root).len(), 1);
    assert_eq!(out.hidden_shapes, 1);
}

#[test]
fn nothing_hidden_is_written_unless_it_is_asked_for() {
    let doc = drawing_of_r28();
    let (out, root) = export(&doc, &SvgOptions::default());
    assert!(hidden_groups(&root).is_empty());
    assert_eq!(fills(&root), [RED]);
    assert_eq!(out.hidden_shapes, 0);
    let pages = [HtmlPage { id: 1, name: "Page-1".to_owned(), data: Vec::new() }];
    let options = HtmlOptions { title: "plan".to_owned(), ..HtmlOptions::default() };
    let web = export_html(&mut Renderer::new(), &doc, &pages, &Arc::new(HtmlLinks::default()), &options, export_limits()).expect("exports");
    let web = String::from_utf8(web.bytes).expect("UTF-8");
    assert!(!web.contains(GREEN) && !web.contains("display=\"none\""), "a web page holds none");
}

#[test]
fn a_drawing_with_no_hidden_layer_has_the_bytes_it_had() {
    let doc = layered(vec![painted(rect(1, 1.0, 1.0, 1.0, 1.0), RED), painted(circle(2, 2.0, 2.0), GREEN).cell("LayerMember", "1")]);
    let (asked, plain) = (export(&doc, &asking()).0, export(&doc, &SvgOptions::default()).0);
    assert_eq!(asked.bytes, plain.bytes);
    assert_eq!(asked.hidden_shapes, 0);
}

#[test]
fn when_the_file_would_pass_its_bytes_the_hidden_shapes_go_first_and_that_is_said() {
    let mut shapes = vec![painted(rect(1, 1.0, 1.0, 1.0, 1.0), RED)];
    shapes.extend((2..202).map(|id| painted(rect(id, 2.0, 2.0, 1.0, 1.0), GREEN).cell("LayerMember", "0")));
    let doc = layered(shapes);
    let visible = export(&doc, &SvgOptions::default()).0.bytes.len();
    let (out, root) = export(&doc, &SvgOptions { hidden: true, max_bytes: visible + 500, ..SvgOptions::default() });
    assert!(out.bytes.len() <= visible + 500);
    assert!(hidden_groups(&root).is_empty(), "no hidden group is left");
    assert_eq!(fills(&root), [RED], "the drawn shapes are whole");
    assert_eq!(skipped(&out), 200, "every hidden shape left out is counted");
    assert_eq!(out.hidden_shapes, 0);
}
