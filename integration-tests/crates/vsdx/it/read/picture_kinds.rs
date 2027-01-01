//! **An `image` relationship may lead to an SVG or a WebP part of another program**: the reader takes the part as the shape's picture, as a part of the six picture formats
//! is taken. The picture an embedded object shows by a relationship of its own stays with the six.
//!
//! Every input is built in code.

use diacraft_doc::{Document, Shape};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};

use crate::{first_shape, read_ok};

fn image() -> String {
    format!("{OD}image")
}

/// A foreign shape with `ID` `id` whose picture is what the relationship `rel` names.
fn foreign(id: u32, rel: &str) -> String {
    shape_with(id, r#" Type="Foreign""#, &format!(r#"<ForeignData ForeignType="Bitmap"><Rel r:id="{rel}"/></ForeignData>"#))
}

/// The content type and the bytes of the picture of `shape`.
fn picture(shape: &Shape) -> Option<(&str, &[u8])> {
    let media = shape.foreign.as_ref()?.picture.as_ref()?;
    Some((&media.content_type, &media.bytes))
}

/// Reads a page and a master that show the part `name` of the content type `kind`, declared by an `Override`, or by the `Default` of its extension.
fn read_shown(name: &str, kind: &str, bytes: &[u8], by_default: bool) -> Document {
    let part = format!("{DIR}/media/{name}");
    let parts = if by_default {
        let extension = name.rsplit('.').next().unwrap();
        Pkg::new().default_type(extension, kind).part_without_override(&part, bytes)
    } else {
        Pkg::new().part(&part, kind, bytes)
    };
    let target = format!("../media/{name}");
    let package = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&foreign(5, "rId1")).rel("rId1", &image(), &target))
        .master(MasterSpec::new(1, "Shown").shapes(&foreign(5, "rId1")).rel("rId1", &image(), &target))
        .with(parts)
        .build();
    read_ok(&package).0
}

#[test]
fn an_svg_or_webp_part_is_the_picture_of_the_shapes_of_a_page_and_of_a_master() {
    let webp = webp_2x2();
    let cases = [("a.svg", "image/svg+xml", SVG_RED), ("a.webp", "image/webp", webp.as_slice())];
    for (name, kind, bytes) in cases {
        for by_default in [false, true] {
            let doc = read_shown(name, kind, bytes, by_default);
            let wanted = Some((kind, bytes));
            assert_eq!(picture(&first_shape(&doc)), wanted, "{name}, a page, by default {by_default}");
            let master = doc.master(1).unwrap();
            assert_eq!(picture(master.shapes.get(0).unwrap()), wanted, "{name}, a master, by default {by_default}");
        }
    }
}

#[test]
fn an_object_takes_no_svg_as_the_picture_that_stands_for_it() {
    let parts = Pkg::new()
        .part(&format!("{DIR}/embeddings/object1.bin"), "application/vnd.openxmlformats-officedocument.oleObject", b"an object")
        .part(&format!("{DIR}/media/a.svg"), "image/svg+xml", SVG_RED)
        .rel(&format!("{DIR}/embeddings/object1.bin"), "rId1", &image(), "../media/a.svg");
    let shape = shape_with(5, r#" Type="Foreign""#, r#"<ForeignData ForeignType="Object" ObjectType="33280"><Rel r:id="rId1"/></ForeignData>"#);
    let package = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&shape).rel("rId1", &format!("{OD}oleObject"), "../embeddings/object1.bin"))
        .with(parts)
        .build();
    let doc = read_ok(&package).0;
    assert_eq!(picture(&first_shape(&doc)), None);
}
