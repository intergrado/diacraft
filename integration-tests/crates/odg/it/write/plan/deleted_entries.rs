//! What a deleted element takes out of the package with it: each entry that it named and that
//! nothing else names, with the manifest rows of each, and no entry that something else names or that nobody named.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, SharedVec};

use crate::package::flat_write::small_png;
use crate::support::drawing::Drawing;
use crate::write::package::write_picture::{entry_names, named, save, shown};
use crate::write::plan::write_core::{Open, PNG, compare, has_part, open, open_bytes, part, part_bytes};

/// The files of the object, with what each holds.
pub(crate) const OBJECT: [(&str, &str); 3] = [
    ("Object 1/content.xml", "<office:document-content/>"),
    ("Object 1/styles.xml", "<office:document-styles/>"),
    ("ObjectReplacements/Object 1", "OBJECT-REPLACEMENT-BYTES"),
];

/// The frame `name`, `top` cm down the page, that holds `inside`.
pub(crate) fn frame(name: &str, top: u32, inside: &str) -> String {
    format!("<draw:frame draw:name=\"{name}\" svg:x=\"2cm\" svg:y=\"{top}cm\" svg:width=\"4cm\" svg:height=\"2cm\">{inside}</draw:frame>")
}

/// An image that shows `href`.
pub(crate) fn image(href: &str) -> String {
    format!("<draw:image xlink:href=\"{href}\"/>")
}

/// What the frame holds: the object and the image that stands for it.
pub(crate) fn object() -> String {
    format!("<draw:object xlink:href=\"./Object 1\"/>{}", image("./ObjectReplacements/Object 1"))
}

/// A drawing of `shapes` on a page, with `files` in its package.
pub(crate) fn drawing(shapes: &[String], files: &[(&str, &[u8])]) -> Drawing {
    let mut d = Drawing::a4().page(&shapes.concat());
    d.files.extend(files.iter().map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec())));
    d
}

/// The frames `a` and `b`, with a picture each.
fn two_pictures() -> Drawing {
    let shapes = [frame("a", 2, &image("Pictures/a.png")), frame("b", 6, &image("Pictures/b.png"))];
    drawing(&shapes, &[("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &PNG[..])])
}

/// The entries of the object.
pub(crate) fn object_files() -> Vec<(&'static str, &'static [u8])> {
    OBJECT.iter().map(|(name, text)| (*name, text.as_bytes())).collect()
}

/// The drawing without the shapes of `names` on its first page.
pub(crate) fn without(doc: &Document, names: &[&str]) -> Document {
    let mut out = doc.clone();
    let page = Arc::make_mut(out.pages.get_mut(0).unwrap());
    let left: Vec<_> = page.shapes.iter().filter(|s| s.name_u.as_deref().is_none_or(|name| !names.contains(&name))).cloned().collect();
    assert_eq!(page.shapes.len() - left.len(), names.len(), "every one of {names:?} is on the page");
    page.shapes = SharedVec::from_vec(left);
    out
}

/// The file of `o` after a save of it without the shapes of `names`, which the reader reads again.
#[track_caller]
fn deleted(o: &Open, names: &[&str]) -> Open {
    let doc = without(&o.doc, names);
    let saved = save(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    assert!(saved.edited);
    let _ = open_bytes(saved.bytes.clone());
    Open { bytes: saved.bytes, doc, index: saved.index }
}

/// `gone` are the only entries that `after` lacks of `before`: neither they nor a row for them is in it.
#[track_caller]
fn assert_only_gone(before: &Open, after: &Open, gone: &[&str]) {
    let mut removed = compare(&before.bytes, &after.bytes).removed;
    removed.sort_unstable();
    assert_eq!(removed, gone);
    let manifest = part(&after.bytes, "META-INF/manifest.xml");
    for name in gone {
        assert!(!manifest.contains(&format!("\"{name}\"")), "a row is left for {name}: {manifest}");
    }
    for name in entry_names(&after.bytes) {
        let own = ["mimetype", "META-INF/manifest.xml"].contains(&name.as_str());
        assert!(own || manifest.contains(&format!("\"{name}\"")), "{name} has no row: {manifest}");
    }
}

/// The picture of a deleted frame goes with its row, and every other entry stays as it was.
#[test]
fn the_picture_of_a_deleted_frame_goes_and_comes_back_with_an_undo() {
    let png = small_png();
    let shapes = [frame("a", 2, &image("Pictures/a.png")), frame("b", 6, &image("Pictures/b.png"))];
    let o = open(&drawing(&shapes, &[("Pictures/a.png", &png[..]), ("Pictures/b.png", &PNG[..])]));
    let after = deleted(&o, &["a"]);
    assert_only_gone(&o, &after, &["Pictures/a.png"]);
    assert_eq!(part_bytes(&after.bytes, "Pictures/b.png"), PNG);

    // The drawing as it was before the delete, saved into the file as it is now.
    let undone = save(&o.doc, &after.bytes, &after.index).unwrap();
    let back = open_bytes(undone.bytes.clone());
    assert_eq!(shown(named(&back.doc, "a")).map(|(bytes, _)| bytes), Some(png.clone()), "the frame shows its picture");
    let holding: Vec<String> = entry_names(&undone.bytes).into_iter().filter(|name| part_bytes(&undone.bytes, name) == png).collect();
    assert_eq!(holding.len(), 1, "{holding:?}");
    assert!(part(&undone.bytes, "META-INF/manifest.xml").contains(&format!("\"{}\"", holding[0])), "with a row");
}

/// V70, last sentence: a picture that a fill of `styles.xml` names too is not the frame's alone.
#[test]
fn a_picture_that_a_fill_image_names_stays_when_its_frame_is_deleted() {
    let o = open(&two_pictures().common("<draw:fill-image draw:name=\"Bg\" xlink:href=\"./Pictures/a.png\" xlink:type=\"simple\"/>"));
    assert_only_gone(&o, &deleted(&o, &["a"]), &[]);
    assert_only_gone(&o, &deleted(&o, &["a", "b"]), &["Pictures/b.png"]);
}

/// A picture that two frames show goes with the last of them, however each spells its name.
#[test]
fn a_picture_that_two_frames_show_goes_with_the_last_of_them() {
    let shapes = [frame("a", 2, &image("Pictures/a%20b.png")), frame("b", 6, &image("./Pictures/a b.png"))];
    let o = open(&drawing(&shapes, &[("Pictures/a b.png", &PNG[..])]));
    let one = deleted(&o, &["a"]);
    assert_only_gone(&o, &one, &[]);
    assert_only_gone(&one, &deleted(&one, &["b"]), &["Pictures/a b.png"]);
    assert_only_gone(&o, &deleted(&o, &["a", "b"]), &["Pictures/a b.png"]);
}

/// A deleted table takes its text and its preview along.
#[test]
fn a_deleted_table_takes_its_preview_along() {
    let table = "<table:table><table:table-row><table:table-cell><text:p>Salary</text:p></table:table-cell></table:table-row></table:table>";
    let shapes = [frame("t", 2, &format!("{table}{}", image("Pictures/TablePreview1.svm"))), frame("b", 6, &image("Pictures/b.png"))];
    let o = open(&drawing(&shapes, &[("Pictures/TablePreview1.svm", &b"PREVIEW-BYTES"[..]), ("Pictures/b.png", &PNG[..])]));
    let after = deleted(&o, &["t"]);
    assert_only_gone(&o, &after, &["Pictures/TablePreview1.svm"]);
    for name in entry_names(&after.bytes) {
        let bytes = part_bytes(&after.bytes, &name);
        for text in ["Salary", "PREVIEW-BYTES"] {
            assert!(!bytes.windows(text.len()).any(|at| at == text.as_bytes()), "{name} holds {text}");
        }
    }
}

/// An object that two frames name goes with the last of them.
#[test]
fn an_object_that_two_frames_name_goes_with_the_last_of_them() {
    let o = open(&drawing(&[frame("a", 2, &object()), frame("b", 6, &object())], &object_files()));
    let one = deleted(&o, &["a"]);
    assert_only_gone(&o, &one, &[]);
    assert_only_gone(&one, &deleted(&one, &["b"]), &OBJECT.map(|(name, _)| name));
}

/// What no element named when the file was read is the file's own.
#[test]
fn an_entry_that_nobody_named_stays() {
    let mut files = object_files();
    files.extend([("Object 9/content.xml", &b"NOBODY-NAMED"[..]), ("Pictures/loose.png", &PNG[..])]);
    let o = open(&drawing(&[frame("a", 2, &object())], &files));
    let after = deleted(&o, &["a"]);
    assert_only_gone(&o, &after, &OBJECT.map(|(name, _)| name));
    assert_eq!(part(&after.bytes, "Object 9/content.xml"), "NOBODY-NAMED");
    assert_eq!(part_bytes(&after.bytes, "Pictures/loose.png"), PNG);
}

/// V76, the saved `.odg`: the object that a paragraph of a deleted text box holds.
#[test]
fn a_deleted_text_box_takes_the_object_in_its_paragraph_along() {
    let inside = format!("<draw:text-box><text:p>see {}</text:p></draw:text-box>", frame("n", 0, &object()));
    let mut files = object_files();
    files.push(("Pictures/b.png", &PNG[..]));
    let o = open(&drawing(&[frame("t", 2, &inside), frame("b", 9, &image("Pictures/b.png"))], &files));
    assert_only_gone(&o, &deleted(&o, &["t"]), &OBJECT.map(|(name, _)| name));
}

/// V198, last sentence but two: a picture that another was put in the place of is a deleted one.
#[test]
fn a_picture_that_was_replaced_goes_as_a_deleted_one_does() {
    let o = open(&two_pictures());
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let old = shape.foreign.as_deref().unwrap();
    let media = Media { part: Arc::from("photo.png"), content_type: Arc::from("image/png"), bytes: Arc::from(small_png()) };
    shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..old.clone() }));
    let saved = save(&doc, &o.bytes, &o.index).unwrap();
    assert_only_gone(&o, &Open { bytes: saved.bytes.clone(), doc, index: saved.index }, &["Pictures/a.png"]);
    assert_eq!(shown(named(&open_bytes(saved.bytes).doc, "a")).map(|(bytes, _)| bytes), Some(small_png()));
}

/// A group and a page take what their shapes name along.
#[test]
fn a_deleted_group_and_a_deleted_page_take_their_pictures_along() {
    let group = format!("<draw:g draw:name=\"g\">{}{}</draw:g>", frame("a", 2, &image("Pictures/a.png")), frame("o", 6, &object()));
    let mut files = object_files();
    files.extend([("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &PNG[..]), ("Pictures/c.png", &PNG[..])]);
    let d = drawing(&[group, frame("b", 9, &image("Pictures/b.png"))], &files).page(&frame("c", 2, &image("Pictures/c.png")));
    let o = open(&d);
    let mut gone = OBJECT.map(|(name, _)| name).to_vec();
    gone.push("Pictures/a.png");
    assert_only_gone(&o, &deleted(&o, &["g"]), &gone);

    let mut doc = o.doc.clone();
    doc.pages.remove(1);
    let saved = save(&doc, &o.bytes, &o.index).unwrap();
    assert_only_gone(&o, &Open { bytes: saved.bytes, doc, index: saved.index }, &["Pictures/c.png"]);
}

/// A link that names a folder of pictures, or a part that makes the package, takes nothing: what is in it is not the element's.
#[test]
fn a_link_to_a_folder_of_pictures_or_to_a_part_of_the_package_takes_nothing() {
    for href in ["Pictures", "./Pictures/", "ObjectReplacements", "content.xml", "META-INF", "Thumbnails/", "Basic", "/", ""] {
        let hostile = format!("<draw:object xlink:href=\"{href}\"/>{}", image("Pictures"));
        let mut files = object_files();
        files.extend([("Pictures/loose.png", &PNG[..]), ("Thumbnails/thumbnail.png", &PNG[..]), ("Basic/script-lc.xml", &b"<x/>"[..])]);
        let o = open(&drawing(&[frame("h", 2, &hostile), frame("b", 6, &object())], &files));
        assert_only_gone(&o, &deleted(&o, &["h"]), &[]);
    }
}

/// A deleted shape and a new one of the same save that names the same entry: the entry stays with the new one.
#[test]
fn an_entry_that_a_new_element_of_the_same_save_names_stays() {
    let inside = format!("<draw:text-box><text:p>words</text:p></draw:text-box>{}", image("Pictures/a.png"));
    let o = open(&drawing(&[frame("t", 2, &inside)], &[("Pictures/a.png", &PNG[..])]));
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut copy = (**page.shapes.get(0).unwrap()).clone();
    copy.id = 77;
    copy.name_u = Some(Arc::from("copy"));
    copy.name = copy.name_u.clone();
    page.shapes = SharedVec::from_vec(vec![Arc::new(copy)]);
    let saved = save(&doc, &o.bytes, &o.index).unwrap();
    let named = part(&saved.bytes, "content.xml").contains("Pictures/a.png");
    assert_eq!(has_part(&saved.bytes, "Pictures/a.png"), named, "the entry is in the package when the new element names it, and only then");
}
