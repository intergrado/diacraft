//! The stencils that a read of one master at a time is held to a whole read of: one of every kind of thing a master, its row and its relationships may hold. All are built in code.

use std::sync::Arc;

use diacraft_doc::{Document, Master, Media, Shape};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell, cell_f, shape, shape_with};
use diacraft_testkit::picture::SVG_RED;
use diacraft_vsdx::{Kind, Variant, WriteOptions, write_with};

use crate::read::reader::fuzz::{Gen, orphan_seed_package, seed_builder};
use crate::write::model::model_writer::{NOW, new_picture_shape, picture};

const OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";

fn content_type(extension: &str) -> &'static str {
    Variant::from_extension(extension).unwrap().content_type()
}

/// Bytes that start as a PNG does and that deflate makes no smaller, so that a large one passes the ratio of an entry.
pub(crate) fn noise(seed: u32, len: usize) -> Vec<u8> {
    let mut g = Gen(u64::from(seed) | 1 << 40);
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    while bytes.len() < len {
        bytes.extend_from_slice(&g.next().to_le_bytes());
    }
    bytes.truncate(len);
    bytes
}

/// A master of `id` with a group of two shapes and a formula.
pub(crate) fn plain(id: u32) -> MasterSpec {
    let members = format!("<Shapes>{}{}</Shapes>", shape(6, &cell("PinX", "1")), shape(7, &cell_f("PinX", "1", "Sheet.5!Width*0.5")));
    let group = shape_with(5, r#" Type="Group""#, &format!("{}{members}", cell("Width", &id.to_string())));
    MasterSpec::new(id, &format!("Master {id}")).attrs(&format!(r#" UniqueID="{{00000000-0000-0000-0000-{id:012}}}""#)).shapes(&group).icon("AAAB")
}

/// A foreign shape of `id` whose picture is what the relationship `rel` names.
fn foreign(id: u32, rel: &str) -> String {
    shape_with(id, r#" Type="Foreign""#, &format!(r#"<ForeignData ForeignType="Bitmap"><Rel r:id="{rel}"/></ForeignData>"#))
}

/// A master of `id` that shows the picture part `media`.
pub(crate) fn picture_master(id: u32, media: &str) -> MasterSpec {
    MasterSpec::new(id, &format!("Picture {id}")).shapes(&foreign(5, "rId1")).rel("rId1", &format!("{OD}image"), &format!("../media/{media}"))
}

/// [`picture_master`] with a second shape, of `letters` letters of text that deflate makes little smaller.
pub(crate) fn long_master(id: u32, media: &str, letters: usize) -> MasterSpec {
    let mut g = Gen(u64::from(id) | 1 << 40);
    let text: String = std::iter::repeat_with(|| format!("{:016x}", g.next())).take(letters / 16).collect();
    picture_master(id, media).shapes(&format!("{}{}", foreign(5, "rId1"), shape(6, &format!("<Text>{text}</Text>"))))
}

/// A `.vssx` of these masters.
pub(crate) fn stencil_of(masters: impl IntoIterator<Item = MasterSpec>) -> VsdxBuilder {
    masters.into_iter().fold(VsdxBuilder::new().document_type(content_type("vssx")), VsdxBuilder::master)
}

/// A `.vssx` of these masters and these picture parts, by the name of each in the folder of pictures.
pub(crate) fn stencil(masters: impl IntoIterator<Item = MasterSpec>, pictures: impl IntoIterator<Item = (String, Vec<u8>)>) -> Vec<u8> {
    let parts = pictures.into_iter().fold(Pkg::new(), |pkg, (name, bytes)| pkg.part(&format!("{DIR}/media/{name}"), "image/png", bytes));
    stencil_of(masters).with(parts).build()
}

/// `builder` with the parts that [`kinds`] name.
pub(crate) fn with_picture(builder: VsdxBuilder) -> VsdxBuilder {
    builder.with(
        Pkg::new()
            .part(&format!("{DIR}/media/a.png"), "image/png", noise(1, 200))
            .part(&format!("{DIR}/media/b.svg"), "image/svg+xml", SVG_RED)
            .part(&format!("{DIR}/embeddings/object1.bin"), OLE, b"an object")
            .rel(&format!("{DIR}/embeddings/object1.bin"), "rId1", &format!("{OD}image"), "../media/a.png"),
    )
}

/// A master of every kind: its row, its part and what its relationships lead to.
pub(crate) fn kinds() -> Vec<MasterSpec> {
    let image = format!("{OD}image");
    let object = shape_with(5, r#" Type="Foreign""#, r#"<ForeignData ForeignType="Object" ObjectType="33280"><Rel r:id="rId1"/></ForeignData>"#);
    vec![
        plain(2),
        picture_master(3, "a.png"),
        picture_master(4, "a.png").attrs(r#" Hidden="1" PatternFlags="33" BaseID="{B}""#),
        MasterSpec::new(5, "Vector").shapes(&foreign(5, "rId1")).rel("rId1", &image, "../media/b.svg"),
        // An embedded object, whose picture is the one its own part leads to, and which two masters show.
        MasterSpec::new(6, "Object").shapes(&object).rel("rId1", &format!("{OD}oleObject"), "../embeddings/object1.bin"),
        MasterSpec::new(7, "Object again").shapes(&object).rel("rId1", &format!("{OD}oleObject"), "../embeddings/object1.bin"),
        // Relationships that lead nowhere: a part the package does not have, an id no row has, a row no shape names.
        MasterSpec::new(8, "Lost").shapes(&foreign(5, "rId1")).rel("rId1", &image, "../media/none.png"),
        MasterSpec::new(9, "No row").shapes(&foreign(5, "rId7")).rel("rId1", &image, "../media/a.png"),
        // Instances of a master before this one, of itself, of one after it and of none.
        MasterSpec::new(10, "Uses").shapes(&format!(
            "{}{}{}{}",
            shape_with(1, r#" Master="2""#, &format!("<Shapes>{}</Shapes>", shape_with(2, r#" MasterShape="6""#, ""))),
            shape_with(3, r#" Master="10""#, ""),
            shape_with(4, r#" Master="11""#, ""),
            shape_with(5, r#" Master="77""#, &cell_f("LinePattern", "1", r#"USE("Master 2")"#)),
        )),
        MasterSpec::new(11, "After").shapes(&shape_with(1, r#" LineStyle="0" FillStyle="9""#, &cell("Width", "1.#INF"))),
        MasterSpec::new(12, "Row only").without_part(),
        // The `ID` of another master, an `ID` two shapes have, and what no field of the model says.
        MasterSpec::new(2, "The same ID").shapes(&format!("{}{}", shape(4, ""), shape(4, &cell("Width", "2")))),
        MasterSpec::new(13, "Kept").shapes(&format!("{}<x:y xmlns:x=\"urn:q\" z=\"1\"/>", shape(4, "<Unknown/><Text>one<cp IX=\"0\"/>two</Text>"))),
    ]
}

/// A stencil of [`kinds`], with the parts they name.
pub(crate) fn rows() -> VsdxBuilder {
    with_picture(stencil_of(kinds()))
}

/// [`rows`] with a masters index that also has a row which is no master, a comment, and a row whose relationship leads nowhere, and with no pages index.
pub(crate) fn rows_beside() -> Vec<u8> {
    let extra = r#"<!-- a note --><MasterShortcut ID="90" ShortcutURL="https://example.invalid/x"/><Master ID="91" Name="Nowhere"><Rel r:id="rId99"/></Master></Masters>"#;
    let index = format!("{DIR}/masters/masters.xml");
    rows()
        .without_pages_part()
        .pkg()
        .map_parts(|name, bytes| {
            if name == index {
                *bytes = String::from_utf8(bytes.clone()).unwrap().replace("</Masters>", extra).into_bytes();
            }
        })
        .build()
}

/// A stencil with a page, a part no reader knows, a picture nothing shows, a theme, a solution of another program and the properties.
pub(crate) fn with_the_rest() -> VsdxBuilder {
    let instance = shape_with(
        8,
        r#" Master="1""#,
        &format!("<Shapes>{}{}</Shapes>", shape_with(9, r#" MasterShape="4""#, ""), shape_with(10, r#" MasterShape="70""#, "")),
    );
    seed_builder().document_type(content_type("vssx")).page(PageSpec::new(3, "Of the master").shapes(&instance)).with(
        Pkg::new().part(&format!("{DIR}/other.bin"), "application/x-other", noise(3, 300)).part(
            &format!("{DIR}/media/unshown.png"),
            "image/png",
            noise(4, 300),
        ),
    )
}

/// Three rows, of which the first and the last name one part.
pub(crate) fn shared_part() -> Vec<u8> {
    let index = format!("{DIR}/masters/masters.xml");
    stencil_of([plain(1), plain(2), plain(3)])
        .pkg()
        .map_parts(|name, bytes| {
            if name == index {
                *bytes = String::from_utf8(bytes.clone()).unwrap().replace("rId3", "rId1").into_bytes();
            }
        })
        .build()
}

/// A file of the type of `extension` with two masters, a page and a macro project.
pub(crate) fn with_macros(extension: &str) -> Vec<u8> {
    let project = Pkg::new().part(&format!("{DIR}/vbaProject.bin"), "application/vnd.ms-office.vbaProject", noise(5, 400)).rel(
        &format!("{DIR}/document.xml"),
        "rId70",
        "http://schemas.microsoft.com/office/2006/relationships/vbaProject", // brand-ok: a URI the format defines
        "vbaProject.bin",
    );
    VsdxBuilder::new()
        .document_type(content_type(extension))
        .master(plain(1))
        .master(plain(2))
        .page(PageSpec::new(1, "P").shapes(&shape_with(1, r#" Master="2""#, "")))
        .with(project)
        .build()
}

/// A master of `id` that shows `media`.
fn showing(id: u32, media: &Arc<Media>) -> Master {
    let name: Arc<str> = Arc::from(format!("Vector {id}"));
    let mut master = Master { id, name: Some(Arc::clone(&name)), name_u: Some(name), ..Master::default() };
    master.shapes.push(Arc::new(new_picture_shape(5, media)));
    master
}

/// The file DiaCraft writes of a stencil.
fn written(doc: &Document) -> Vec<u8> {
    let options = WriteOptions { now: Some(NOW), variant: Some(Variant { kind: Kind::Stencil, macro_enabled: false }), ..WriteOptions::default() };
    write_with(doc, None, &options).unwrap_or_else(|e| panic!("the stencil is written: {e}")).bytes
}

/// A stencil that DiaCraft wrote, with what it carries: two masters that show one SVG with one PNG in its place, and one whose shape keeps what the other format said of it.
pub(crate) fn carried() -> Vec<u8> {
    let svg = Arc::new(Media { part: Arc::from("a.svg"), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(SVG_RED) });
    let mut doc = Document::new_blank();
    doc.add_master(showing(1, &svg)).unwrap();
    doc.add_master(showing(2, &svg)).unwrap();
    let mut master = Master { id: 3, name: Some(Arc::from("Third")), name_u: Some(Arc::from("Third")), ..Master::default() };
    let mut one = Shape::new(1);
    one.ext.make_mut().odf.style_name = Some(Arc::from("gr9"));
    master.shapes.push(Arc::new(one));
    doc.add_master(master).unwrap();
    doc.stand_ins.insert(svg, picture("", &noise(6, 500)), false);
    written(&doc)
}

/// A stencil that DiaCraft wrote, of two masters that show a small SVG each, with a PNG of `len` bytes in the place of each.
pub(crate) fn large_stand_ins(len: usize) -> Vec<u8> {
    let mut doc = Document::new_blank();
    for id in 1..=2 {
        let svg = Arc::new(Media { part: Arc::from("a.svg"), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(SVG_RED) });
        doc.add_master(showing(id, &svg)).unwrap();
        doc.stand_ins.insert(svg, picture("", &noise(id, len)), false);
    }
    written(&doc)
}

/// A stencil that DiaCraft wrote, whose `masters` masters show one SVG of about `len` bytes: with one PNG in its place, or with a PNG for each.
pub(crate) fn one_original(masters: u32, len: usize, png_of_each: bool) -> Vec<u8> {
    let digits: String = noise(7, len / 2).iter().map(|byte| format!("{byte:02x}")).collect();
    let bytes: Arc<[u8]> = Arc::from(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><!--{digits}--></svg>"#).into_bytes());
    let mut doc = Document::new_blank();
    let mut last: Option<Arc<Media>> = None;
    for id in 1..=masters {
        let svg = match last.take().filter(|_| !png_of_each) {
            Some(svg) => svg,
            None => {
                let svg = Arc::new(Media { part: Arc::from("a.svg"), content_type: Arc::from("image/svg+xml"), bytes: Arc::clone(&bytes) });
                doc.stand_ins.insert(Arc::clone(&svg), picture("", &noise(id, 500)), false);
                svg
            }
        };
        doc.add_master(showing(id, &svg)).unwrap();
        last = Some(svg);
    }
    written(&doc)
}

/// Every stencil here, and those other tests of this crate make, each with a name for a message.
pub(crate) fn all() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("no master", stencil([], [])),
        ("no masters index", VsdxBuilder::new().document_type(content_type("vssx")).without_masters_part().build()),
        ("plain masters", stencil((1..=5).map(plain), [])),
        ("masters of every kind", rows().build()),
        ("rows that are no master", rows_beside()),
        ("rows that name one part", shared_part()),
        ("a page and parts beside the masters", with_the_rest().build()),
        ("a macro project", with_macros("vssm")),
        ("what DiaCraft carries", carried()),
        ("a little of everything", seed_builder().document_type(content_type("vssx")).build()),
        ("a theme with no relationship", orphan_seed_package().build()),
        ("data of the other format", crate::carry::carry::carried_seed()),
        ("a stencil saved as it is", crate::write::build::formats::package("vssx")),
    ]
}
