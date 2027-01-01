//! Files of many shapes of the kind a diagram has, for what a save of them holds.

use diacraft_testkit::package::{PageSpec, VsdxBuilder};

/// A shape of fourteen cells, two of them formulas, a path of five rows and a text. **Its path is its own** (a value that depends on `i`), so that a reader that shares what is equal shares nothing of
/// these.
fn shape(i: usize, text: &str) -> String {
    let (x, y) = (format!("{}.{}", i % 997, i % 89), format!("{}.{}", i / 997, i % 83));
    let plain =
        [("Angle", "0"), ("FlipX", "0"), ("FlipY", "0"), ("ResizeMode", "0"), ("LineWeight", "0.01"), ("LineColor", "0"), ("FillForegnd", "1")];
    let cells: String = plain.iter().map(|(name, value)| format!("<Cell N=\"{name}\" V=\"{value}\"/>")).collect();
    let points = [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "Height"), ("LineTo", "0", "0")];
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(ix, (kind, px, py))| {
            format!("<Row T=\"{kind}\" IX=\"{}\"><Cell N=\"X\" V=\"1\" F=\"{px}\"/><Cell N=\"Y\" V=\"{i}\" F=\"{py}\"/></Row>", ix + 1)
        })
        .collect();
    format!(
        "<Shape ID=\"{}\" Type=\"Shape\" Name=\"Process\" NameU=\"Process\"><Cell N=\"PinX\" V=\"{x}\"/><Cell N=\"PinY\" V=\"{y}\"/>\
         <Cell N=\"Width\" V=\"1\"/><Cell N=\"Height\" V=\"0.75\"/><Cell N=\"LocPinX\" V=\"0.5\" F=\"Width*0.5\"/><Cell N=\"LocPinY\" V=\"0.375\" F=\"Height*0.5\"/>{cells}\
         <Cell N=\"FillPattern\" V=\"1\"/><Section N=\"Geometry\" IX=\"0\"><Cell N=\"NoFill\" V=\"0\"/><Cell N=\"NoLine\" V=\"0\"/>{rows}</Section>\
         <Text><cp IX=\"0\"/>{text}</Text></Shape>",
        i + 1
    )
}

/// The `.vsdx` of `shapes` plain shapes over so many equal pages.
pub(super) fn file(shapes: usize, pages: usize) -> Vec<u8> {
    file_with_texts(shapes, pages, |_| "Label".to_owned())
}

/// The same file with the text that `text` gives each shape.
pub(super) fn file_with_texts(shapes: usize, pages: usize, text: impl Fn(usize) -> String) -> Vec<u8> {
    let per_page = shapes.div_ceil(pages);
    let mut file = VsdxBuilder::new();
    for page in 0..pages {
        let of_page: String = (page * per_page..((page + 1) * per_page).min(shapes)).map(|i| shape(i, &text(i))).collect();
        let id = u32::try_from(page + 1).unwrap();
        file = file
            .page(PageSpec::new(id, &format!("Page {id}")).sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&of_page));
    }
    file.build()
}
