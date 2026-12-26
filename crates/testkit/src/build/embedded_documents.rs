//! The drawing of two embedded documents that the preservation vectors call **the file D**, made in code.
//!
//! One page part with three shapes: `ID` 5 and `ID` 6 of `Type` `Foreign` that show an object each, and the rectangle `ID` 7. Shape 5 names `rId1`, which leads to `document1.docx`, and shape 6
//! names `rId2`, which leads to `document2.docx`. Each document has one row of its own, to the picture that stands for it. The bytes of a document hold a text of its own, so that a test looks for
//! the text in every entry of a file, and not for a name.

use super::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, cell};

/// What the first document holds.
pub const FIRST: &str = "FIRST-SECRET";
/// What the second document holds.
pub const SECOND: &str = "SECOND-SECRET";

/// The bytes of a document.
const DOCUMENT_BYTES: usize = 3_000;

/// The bytes of a document that holds `text`: 3,000 of them, which begin as an archive does. The rest is made from the text, so that two documents differ in more than it.
pub fn document(text: &str) -> Vec<u8> {
    let mut out = b"PK\x03\x04".to_vec();
    out.extend_from_slice(text.as_bytes());
    let mut state = text.bytes().fold(7u32, |sum, byte| sum.wrapping_mul(31).wrapping_add(u32::from(byte)));
    while out.len() < DOCUMENT_BYTES {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        out.push((state >> 16) as u8);
    }
    out.truncate(DOCUMENT_BYTES);
    out
}

/// A metafile of one red rectangle `wide` units wide: another number is another picture.
pub fn metafile(wide: i32) -> Vec<u8> {
    let record = |kind: u32, body: &[u32]| -> Vec<u8> {
        let words = [kind, (body.len() as u32 + 2) * 4].into_iter().chain(body.iter().copied());
        words.flat_map(u32::to_le_bytes).collect()
    };
    let wide = wide as u32;
    let records = [
        // A red brush, and no pen.
        record(39, &[1, 0, 0x0000_00FF, 0]),
        record(37, &[1]),
        record(37, &[0x8000_0008]),
        // A polygon of four points.
        record(3, &[0, 0, wide, 39, 4, 10, 10, wide, 10, wide, 30, 10, 30]),
        record(14, &[0, 16, 20]),
    ];
    let body: Vec<u8> = records.concat();
    let size = body.len() as u32 + 88;
    let count = records.len() as u32 + 1;
    let header = [0, 0, wide, 39, 0, 0, wide * 100, 4_000, 0x464D_4520, 0x0001_0000, size, count, 2, 0, 0, 0, 1_000, 500, 200, 100];
    [record(1, &header), body].concat()
}

/// A shape of `Type` `Foreign` with the `ID` `id` that shows an object through the relationship `rel`.
pub fn object(id: u32, rel: &str) -> String {
    let frame = [("PinX", "2"), ("PinY", "5"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5")];
    let image = [("ImgOffsetX", "0"), ("ImgOffsetY", "0"), ("ImgWidth", "2"), ("ImgHeight", "1")];
    let cells: String = frame.iter().chain(&image).map(|(name, value)| cell(name, value)).collect();
    format!(r#"<Shape ID="{id}" Type="Foreign">{cells}<ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="{rel}"/></ForeignData></Shape>"#)
}

/// The rectangle of the drawing.
pub fn rectangle(id: u32) -> String {
    let frame = [("PinX", "7"), ("PinY", "3"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let cells: String = frame.iter().map(|(name, value)| cell(name, value)).collect();
    let rows = [("RelMoveTo", 0, 0), ("RelLineTo", 1, 0), ("RelLineTo", 1, 1), ("RelLineTo", 0, 1), ("RelLineTo", 0, 0)];
    let rows: String =
        (1..).zip(rows).map(|(ix, (kind, x, y))| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#)).collect();
    format!(r#"<Shape ID="{id}" Type="Shape">{cells}<Section N="Geometry" IX="0">{rows}</Section></Shape>"#)
}

/// The type of a row to an embedded document.
pub fn package_type() -> String {
    format!("{OD}package")
}

/// The name of the part of document `n`.
pub fn document_part(n: u32) -> String {
    format!("{DIR}/embeddings/document{n}.docx")
}

/// The name of the part of the picture that stands for document `n`.
pub fn picture_part(n: u32) -> String {
    format!("{DIR}/media/image{n}.emf")
}

/// The two documents with their pictures and rows, and the two `Default` rows that give them their types.
pub fn documents() -> Pkg {
    let kinds =
        Pkg::new().default_type("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document").default_type("emf", "image/x-emf");
    [(1, FIRST), (2, SECOND)].into_iter().fold(kinds, |parts, (n, text)| {
        parts.part_without_override(&document_part(n), document(text)).part_without_override(&picture_part(n), metafile(40 + n as i32 * 10)).rel(
            &document_part(n),
            "rId1",
            &format!("{OD}image"),
            &format!("../media/image{n}.emf"),
        )
    })
}

/// The page of the drawing, with `more` shapes after its three.
pub fn page(more: &str) -> PageSpec {
    PageSpec::new(1, "Page-1")
        .sheet(&format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5")))
        .shapes(&format!("{}{}{}{more}", object(5, "rId1"), object(6, "rId2"), rectangle(7)))
        .rel("rId1", &package_type(), "../embeddings/document1.docx")
        .rel("rId2", &package_type(), "../embeddings/document2.docx")
}

/// The file D, still to be given more.
pub fn drawing() -> VsdxBuilder {
    VsdxBuilder::new().page(page("")).with(documents())
}
