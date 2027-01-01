//! The pictures of fills that no shape, master, style of a shape or background uses, as a drawing that was read holds them: an automatic style is
//! in use while something names it, and no longer.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_odg::unshown;

use crate::support::drawing::Drawing;
use crate::write::plan::deleted_entries::without;
use crate::write::plan::write_core::PNG;

const FILL: &str = "<style:graphic-properties draw:fill=\"bitmap\" draw:fill-image-name=\"Bricks\"/>";

/// A rectangle `name`, `top` cm down the page, with the automatic style `style`.
fn rectangle(name: &str, top: u32, style: &str) -> String {
    format!("<draw:rect draw:name=\"{name}\" draw:style-name=\"{style}\" svg:x=\"2cm\" svg:y=\"{top}cm\" svg:width=\"4cm\" svg:height=\"2cm\"/>")
}

/// The automatic style `name` of the family `family`, with the fill `Bricks`.
fn bricks(name: &str, family: &str) -> String {
    let properties = if family == "drawing-page" { FILL.replace("graphic-properties", "drawing-page-properties") } else { FILL.to_owned() };
    format!("<style:style style:name=\"{name}\" style:family=\"{family}\">{properties}</style:style>")
}

/// A drawing of `shapes` on a page that knows the fill picture `Bricks`.
fn drawing(shapes: &[String]) -> Drawing {
    let mut d = Drawing::a4().common("<draw:fill-image draw:name=\"Bricks\" xlink:href=\"Pictures/bricks.png\" xlink:type=\"simple\"/>");
    d.files.push(("Pictures/bricks.png".to_owned(), PNG.to_vec()));
    d.page(&shapes.concat())
}

fn fills(doc: &Document) -> Vec<String> {
    unshown(doc).fills.into_iter().map(|fill| fill.name).collect()
}

#[test]
fn the_fill_of_an_automatic_style_is_used_until_its_last_shape_is_gone() {
    let shapes = [rectangle("a", 2, "gr3"), rectangle("b", 6, "gr3"), rectangle("c", 10, "gr4")];
    let (doc, _) = drawing(&shapes).auto(&bricks("gr3", "graphic")).read();
    assert!(fills(&doc).is_empty());
    assert!(fills(&without(&doc, &["a"])).is_empty(), "the other rectangle shows it");
    assert_eq!(fills(&without(&doc, &["a", "b"])), ["Bricks"]);
}

#[test]
fn the_fill_that_the_cells_of_its_last_shape_moved_on_from_is_used_by_nothing() {
    let (doc, _) = drawing(&[rectangle("a", 2, "gr3")]).auto(&bricks("gr3", "graphic")).read();
    let mut other = doc.clone();
    let page = Arc::make_mut(other.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    // A fill picture is read as no fill, and a person fills the shape with a colour.
    assert_eq!(shape.sheet.cell("FillPattern").and_then(|cell| cell.value.as_ref()).and_then(Value::number), Some(0.0));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("FillPattern"), Cell::constant(Value::from_number(1.0).unwrap()));
    assert_eq!(fills(&other), ["Bricks"]);
    assert!(fills(&doc).is_empty());
}

#[test]
fn the_fill_of_a_background_or_of_a_style_that_kept_markup_names_stays() {
    // The style of a page is the page's, and no shape names it.
    let mut background = drawing(&[rectangle("a", 2, "gr4")]).auto(&bricks("dp1", "drawing-page"));
    background.pages = background.pages.replacen("<draw:page ", "<draw:page draw:style-name=\"dp1\" ", 1);
    assert!(fills(&without(&background.read().0, &["a"])).is_empty());
    // A frame in a text is markup that the text of its shape keeps as it was.
    let inside =
        "<draw:frame draw:style-name=\"gr3\" text:anchor-type=\"as-char\" svg:width=\"1cm\" svg:height=\"1cm\"><draw:text-box/></draw:frame>";
    let text = rectangle("t", 6, "gr4").replacen("/>", &format!("><text:p>see {inside}</text:p></draw:rect>"), 1);
    let (doc, _) = drawing(&[rectangle("a", 2, "gr3"), text]).auto(&bricks("gr3", "graphic")).read();
    assert!(fills(&without(&doc, &["a"])).is_empty(), "the frame in the text shows it");
    assert_eq!(fills(&without(&doc, &["a", "t"])), ["Bricks"]);
}
