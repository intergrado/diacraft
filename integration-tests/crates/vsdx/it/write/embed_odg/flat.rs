//! The pictures of a flat drawing (`.fodg`) saved as `.vsdx`: a Windows metafile is a picture there too, without the placeable record that its file may have. The metafiles are made here record by record.

use diacraft_testkit::fixtures::blank_session;
use diacraft_testkit_base::base64::base64;

use super::support::{Dir, at};
use crate::read_ok;

/// One record of a Windows metafile: its size in words, its function and its parameters.
fn record(function: u16, params: &[u8]) -> Vec<u8> {
    let mut out = u32::try_from((6 + params.len()) / 2).unwrap().to_le_bytes().to_vec();
    out.extend(function.to_le_bytes());
    out.extend(params);
    out
}

fn words(values: &[i16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A window of 120 by 80 units and one line from corner to corner, in a metafile in memory.
fn in_memory() -> Vec<u8> {
    let records = [record(0x020B, &words(&[0, 0])), record(0x020C, &words(&[80, 120])), record(0x0325, &words(&[2, 0, 0, 100, 70]))];
    let body: Vec<u8> = records.iter().flatten().copied().chain(record(0, &[])).collect();
    let mut out = words(&[1, 9, 0x0300]);
    out.extend(u32::try_from((18 + body.len()) / 2).unwrap().to_le_bytes());
    out.extend(words(&[0, 0, 0, 0]));
    out.extend(body);
    out
}

/// The same behind a placeable record of the box 0, 0, 120, 80 at 96 units to the inch.
fn placeable() -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
    out.extend(words(&[0, 0, 120, 80, 96, 0, 0, 0]));
    out.extend(in_memory());
    out
}

/// A flat drawing with one page of A4 and one frame that shows `picture`, inline.
fn flat_drawing(picture: &[u8]) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:automatic-styles><style:page-layout style:name="PM"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM"/></office:master-styles><office:body><office:drawing><draw:page draw:name="page1" draw:master-page-name="Default"><draw:frame svg:x="2cm" svg:y="2cm" svg:width="6cm" svg:height="4cm"><draw:image><office:binary-data>{}</office:binary-data></draw:image></draw:frame></draw:page></office:drawing></office:body></office:document>"#,
        base64(picture)
    )
}

#[test]
fn a_windows_metafile_of_a_flat_drawing_is_a_picture_of_the_vsdx_file() {
    // The box of the record, 120 by 80 units at 96 to the inch, in hundredths of a millimetre.
    for (wmf, size) in [(in_memory(), [None, None]), (placeable(), [Some("3175"), Some("2117")])] {
        let dir = Dir::new();
        std::fs::write(dir.path("start.fodg"), flat_drawing(&wmf)).unwrap();
        let mut session = blank_session();
        session.execute("file.open", &at(&dir.path("start.fodg")).parse().unwrap()).unwrap();
        session.execute("file.save_as", &at(&dir.path("end.vsdx")).parse().unwrap()).unwrap();
        let (doc, _) = read_ok(&std::fs::read(dir.path("end.vsdx")).unwrap());
        let shape = doc.pages.get(0).and_then(|page| page.shapes.get(0)).expect("the picture's shape");
        let foreign = shape.foreign.as_ref().expect("a picture");
        assert_eq!(foreign.attr("ForeignType"), Some("EnhMetaFile"));
        assert_eq!(["ExtentX", "ExtentY"].map(|name| foreign.attr(name)), size);
        let media = foreign.picture.as_ref().expect("the reader shows the picture");
        assert_eq!(&*media.bytes, &in_memory()[..]);
        assert_eq!(&*media.content_type, "image/x-emf", "the type the format's own files give a Windows metafile");
        assert!(media.part.ends_with(".emf"), "{}", media.part);
    }
}
