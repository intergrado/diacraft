use std::collections::HashSet;

use diacraft_container::Work;
use diacraft_container::zip::{ArchiveWriter, Method};
use diacraft_doc::package::TakenOut;

use super::*;
use crate::limits::Limits;
use crate::package::MANIFEST_PATH;

fn fill(name: &str, href: &str, bytes: &[u8]) -> Definition {
    let element = RawElement {
        name: Arc::from("draw:fill-image"),
        attrs: RawAttrs::from_pairs([("draw:name", name), ("xlink:href", href)]),
        children: Vec::new(),
    };
    Definition { family: DefFamily::FillImage, name: Arc::from(name), element: Arc::new(element), bytes: Some(Arc::from(bytes)) }
}

fn package(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let media = "application/vnd.oasis.opendocument.graphics";
    let mut writer = ArchiveWriter::new();
    writer.add("mimetype", media.as_bytes(), Method::Stored).unwrap();
    writer.add("content.xml", b"<a/>", Method::Deflated).unwrap();
    let mut rows = String::new();
    for &(name, bytes) in entries {
        writer.add(name, bytes, Method::Deflated).unwrap();
        rows.push_str(&format!("<manifest:file-entry manifest:full-path=\"{name}\" manifest:media-type=\"image/png\"/>"));
    }
    let manifest = format!(
        "<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{media}\"/>{rows}</manifest:manifest>"
    );
    writer.add(MANIFEST_PATH, manifest.as_bytes(), Method::Deflated).unwrap();
    writer.finish().unwrap()
}

#[test]
fn two_fill_pictures_that_come_back_get_their_own_entries() {
    let one = fill("Fill One", "./Pictures/a.png", b"one");
    let two = fill("Fill Two", "./Pictures/a 2.png", b"two");
    let mut doc = Document::empty();
    doc.ext.make_mut().odf.definitions.push(one.clone());
    doc.ext.make_mut().odf.definitions.push(two.clone());
    doc.named_leads.record_taken_out(TakenOut { fills: vec![one, two], ..TakenOut::default() });
    let baseline = Document::empty();
    let bytes = package(&[("Pictures/a.png", b"old")]);
    let mut open_work = Work::default();
    let mut opened = crate::package::open(&bytes, &Limits::default(), &mut open_work).unwrap();
    let found = plan(&doc, &baseline, &mut opened, &mut WriteWork::default()).unwrap();
    assert_eq!(found.add.len(), 2, "{:?}", found.add);
    let names: HashSet<&str> = found.add.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names.len(), 2, "{:?}", found.add);
    let first = found.add.iter().find(|(name, _, _)| name == "Pictures/a 2.png").unwrap();
    assert_eq!(&*first.1, &b"one"[..]);
    let second = found.add.iter().find(|(name, _, _)| name == "Pictures/a 2 2.png").unwrap();
    assert_eq!(&*second.1, &b"two"[..]);
}
