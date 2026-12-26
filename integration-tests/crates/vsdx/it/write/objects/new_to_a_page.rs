//! **A frame of an `.odg` put on a page that the file has is written by the save into the file**, as one on a new page is: with its object as an embedding where that can be one, else with its picture,
//! and its markup and the entries it names beside it in DiaCraft's part. An undo after a save brings such a frame back to its page.

use std::sync::Arc;

use diacraft_doc::{Document, Format, Part, Shape, SharedVec};
use diacraft_vsdx::{OriginalBytes, Written, write_with};

use super::objects::{CLASS, PNG, PNG_B, base, compound, element, embeddings, entry, frame, frame_6, options, replacement};
use crate::read_ok;

/// An entry of an object that is a folder, which no embedding can hold.
const CHART: &[u8] = b"<office:document-content>CHART</office:document-content>";

/// `doc` with `shapes` on its first page and `parts` beside them.
fn with(doc: &Document, shapes: Vec<Shape>, parts: Vec<Arc<Part>>) -> Document {
    let mut out = doc.clone();
    let page = Arc::make_mut(out.pages.get_mut(0).unwrap());
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    for part in parts {
        out.parts.push(part);
    }
    out
}

/// A frame of the object `./Object 1`, a folder, and the entry of it.
fn chart(id: u32) -> (Shape, Vec<Arc<Part>>) {
    let link = [("xlink:href", "./Object 1"), ("xlink:type", "simple"), ("xlink:show", "embed"), ("xlink:actuate", "onLoad")];
    let shown = replacement("ObjectReplacements/Object 1", &PNG_B);
    (frame(id, element("draw:object", &link, Vec::new()), Some(&shown)), vec![entry("Object 1/content.xml", "text/xml", CHART)])
}

/// `doc` without the entries that `last` wrote as embeddings, as the engine gives the baseline to the next save, and the drawing when each of its frames names its row.
fn without_embedded(doc: &Document, last: &Written) -> Document {
    let went = |part: &Part| part.format == Format::Odf && last.natively.iter().any(|name| **name == *part.name);
    let mut out = doc.clone();
    out.parts = SharedVec::from_vec(doc.parts.iter().filter(|part| !went(part)).cloned().collect());
    out
}

fn save_into(doc: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &options()).unwrap_or_else(|e| panic!("refused: {e}"))
}

/// What the shape `id` of the first page says that it is, and the bytes of the picture it shows.
fn shown(doc: &Document, id: u32) -> (Option<String>, Option<Vec<u8>>) {
    let page = doc.pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap_or_else(|| panic!("no shape {id}"));
    let foreign = shape.foreign.as_ref().unwrap_or_else(|| panic!("shape {id} shows nothing"));
    (foreign.attr("ForeignType").map(str::to_owned), foreign.picture.as_ref().map(|picture| picture.bytes.to_vec()))
}

#[test]
fn a_frame_put_on_a_page_that_the_file_has_is_written_whole_and_the_save_after_it_is_no_edit() {
    let original = base();
    let (read, _) = read_ok(&original);
    let ((ole, mut parts), (chart, more)) = (frame_6(50), chart(51));
    parts.extend(more);
    let edited = with(&read, vec![ole, chart], parts);
    let written = save_into(&edited, &original, &read);
    let (back, report) = read_ok(&written.bytes);
    assert_eq!(report.warning_count("picture_unresolved"), 0, "{:?}", report.warnings);
    assert_eq!(shown(&back, 50), (Some("Object".to_owned()), Some(PNG.to_vec())));
    assert_eq!(shown(&back, 51), (Some("Bitmap".to_owned()), Some(PNG_B.to_vec())));
    assert_eq!(embeddings(&written.bytes), ["/visio/embeddings/_rels/oleObject1.bin.rels", "/visio/embeddings/oleObject1.bin"]);
    assert!(back.parts.iter().any(|part| part.format == Format::Vsdx && *part.bytes == compound(CLASS)[..]));
    let riding: Vec<(&str, &[u8])> = back.parts.iter().filter(|part| part.format == Format::Odf).map(|part| (&*part.name, &*part.bytes)).collect();
    assert_eq!(riding, [("Object 1/content.xml", CHART)], "the object that no embedding holds is beside the drawing");
    // The drawing holds the frame as it was before the save, which names no row. The engine leaves its entry in the drawing; without it the file's object is the frame's as well.
    let baseline = without_embedded(&written.document, &written);
    for (what, drawing) in [("with the entry", edited.clone()), ("without it", without_embedded(&edited, &written))] {
        let again = save_into(&drawing, &written.bytes, &baseline);
        assert!(again.bytes == written.bytes, "{what}: the save after it is no edit (rewritten {:?})", again.rewritten);
        assert!(
            again.document.parts.iter().any(|part| *part.bytes == compound(CLASS)[..]),
            "{what}: the baseline holds the object that the file holds"
        );
    }
}

/// The frame of the file moved into a new group: the object is not written a second time, and not let go.
#[test]
fn a_frame_that_names_no_row_keeps_the_object_of_the_file_inside_a_group_too() {
    let original = base();
    let (read, _) = read_ok(&original);
    let (ole, parts) = frame_6(50);
    let written = save_into(&with(&read, vec![ole.clone()], parts.clone()), &original, &read);
    let mut group = Shape { id: 60, kind: diacraft_doc::ShapeType::Group, ..Shape::default() };
    group.children.push(Arc::new(ole));
    let again = save_into(&with(&read, vec![group], parts), &written.bytes, &without_embedded(&written.document, &written));
    assert_eq!(embeddings(&again.bytes), embeddings(&written.bytes));
    let (back, _) = read_ok(&again.bytes);
    let frame = back.pages.get(0).unwrap().shapes.walk().find(|(shape, _)| shape.id == 50).unwrap().0;
    assert_eq!(frame.foreign.as_ref().unwrap().attr("ForeignType"), Some("Object"));
}

/// Another object in the frame, with the same picture: this writer changes no object of a file, and says so, and never leaves the old one there without a word.
#[test]
fn a_frame_of_another_object_is_not_taken_for_the_one_of_the_file() {
    let original = base();
    let (read, _) = read_ok(&original);
    let (ole, parts) = frame_6(50);
    let written = save_into(&with(&read, vec![ole.clone()], parts), &original, &read);
    let other = compound([9; 16]);
    let edited = with(&read, vec![ole], vec![entry("Object 3", "application/vnd.sun.star.oleobject", &other)]);
    let baseline = without_embedded(&written.document, &written);
    let refused = write_with(&edited, Some(&OriginalBytes { bytes: &written.bytes, baseline: Some(&baseline) }), &options());
    assert!(refused.is_err(), "the save says that it cannot write the other object");
}

#[test]
fn a_frame_in_a_group_that_came_back_is_written_and_two_frames_of_one_object_share_it() {
    let original = base();
    let (read, _) = read_ok(&original);
    // One object with one picture: two frames that a copy made hold the picture once.
    let ((one, parts), (mut two, _)) = (frame_6(61), frame_6(62));
    two.foreign.clone_from(&one.foreign);
    let mut group = Shape { id: 60, kind: diacraft_doc::ShapeType::Group, ..Shape::default() };
    group.children.push(Arc::new(one));
    let edited = with(&read, vec![group, two], parts);
    let written = save_into(&edited, &original, &read);
    let (back, _) = read_ok(&written.bytes);
    let page = back.pages.get(0).unwrap();
    let rows: Vec<Option<&str>> =
        page.shapes.walk().filter_map(|(shape, _)| shape.foreign.as_ref()).map(|foreign| foreign.rel_id.as_deref()).collect();
    assert!(rows.len() == 2 && rows[0].is_some() && rows[0] == rows[1], "{rows:?}");
    assert_eq!(embeddings(&written.bytes).len(), 2, "one object and its relationships");
}
