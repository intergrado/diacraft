//! A fill picture whose definition the save takes out or puts back.

use diacraft_doc::Document;
use diacraft_odg::{unshown, without_unshown};

use crate::support::drawing::Drawing;
use crate::write::package::write_picture::{PNG_HEAD, noise, picture};
use crate::write::plan::deleted_entries::without;
use crate::write::plan::write_core::{Open, has_part, open, open_bytes, part, part_bytes, real};
use crate::write::shapes::write_new::push_shape;

const FILL: &str = "<style:graphic-properties draw:fill=\"bitmap\" draw:fill-image-name=\"Bricks\"/>";

/// The definition of the fill picture `Bricks`, with `inside` between its tags and `href` as its picture.
fn definition(href: &str, inside: &str) -> String {
    format!("<draw:fill-image draw:name=\"Bricks\" xlink:href=\"{href}\" xlink:type=\"simple\">{inside}</draw:fill-image>")
}

/// The same definition written as one tag.
fn one_tag(href: &str) -> String {
    format!("<draw:fill-image draw:name=\"Bricks\" xlink:href=\"{href}\" xlink:type=\"simple\"/>")
}

/// A drawing of one rectangle filled with the picture `href`.
fn drawing(definition: &str, href: &str, bytes: &[u8]) -> Drawing {
    let style = format!("<style:style style:name=\"gr3\" style:family=\"graphic\">{FILL}</style:style>");
    let mut d = Drawing::a4()
        .common(definition)
        .auto(&style)
        .page("<draw:rect draw:name=\"a\" draw:style-name=\"gr3\" svg:x=\"2cm\" svg:y=\"2cm\" svg:width=\"4cm\" svg:height=\"2cm\"/>");
    d.files.push((href.to_owned(), bytes.to_vec()));
    d
}

/// The `xlink:href` of the fill picture definition named `name` in `styles`.
fn fill_href(styles: &str, name: &str) -> String {
    let at = styles.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no fill picture {name}: {styles}"));
    let tag = &styles[styles[..at].rfind('<').unwrap_or(0)..];
    let start = tag.find("xlink:href=\"").unwrap_or_else(|| panic!("no href: {tag}"));
    tag[start + "xlink:href=\"".len()..].split('"').next().unwrap_or_else(|| panic!("no end of href: {tag}")).to_owned()
}

/// Take the one shape `a` and the fill picture it was the only user of out of the drawing, as "Remove Objects and Pictures No Shape Shows" does.
fn remove_unshown(o: &Open) -> Document {
    let gone = without(&o.doc, &["a"]);
    let parts = unshown(&gone);
    assert_eq!(parts.fills.len(), 1, "the fill picture is no shape's");
    let (doc, taken) = without_unshown(&gone, &parts, false);
    assert_eq!(taken.fills.len(), 1, "the fill picture was taken out");
    doc.named_leads.record_taken_out(taken);
    doc
}

/// A fill that comes back after another picture took its entry's name is written with its own picture under another name.
#[test]
fn a_fill_picture_that_comes_back_gets_another_entry_name_than_the_picture_that_took_its_name() {
    let red = noise(&PNG_HEAD, 64, 1);
    let blue = noise(&PNG_HEAD, 64, 2);
    let o = open(&drawing(&one_tag("Pictures/image1.png"), "Pictures/image1.png", &red));
    let mut gone = remove_unshown(&o);
    let first = real(&gone, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the first save is refused: {e}"));
    assert!(!has_part(&first.bytes, "Pictures/image1.png"), "the fill's picture went with it");
    push_shape(&mut gone, picture(2, "Picture.1", (2.0, 8.0, 3.0, 2.0), &blue));
    let second = real(&gone, &first.bytes, &first.index).unwrap_or_else(|e| panic!("the second save is refused: {e}"));
    assert_eq!(part_bytes(&second.bytes, "Pictures/image1.png"), blue, "the inserted picture took the free name");
    let saved = real(&o.doc, &second.bytes, &second.index).unwrap_or_else(|e| panic!("the save after the undo is refused: {e}"));
    let styles = part(&saved.bytes, "styles.xml");
    let href = fill_href(&styles, "Bricks");
    assert_ne!(href, "Pictures/image1.png", "the fill picture gets another entry name: {styles}");
    assert_eq!(part_bytes(&saved.bytes, &href), red, "the entry the fill names holds the red picture");
    let _ = open_bytes(saved.bytes);
}

/// A fill picture over two tags that hold only white space is a definition with no elements and is taken out.
#[test]
fn a_fill_picture_definition_with_only_white_space_between_its_tags_is_taken_out() {
    for (what, inside) in [("nothing", ""), ("white space", "\n    ")] {
        let o = open(&drawing(&definition("Pictures/bricks.png", inside), "Pictures/bricks.png", &noise(&PNG_HEAD, 64, 3)));
        let doc = remove_unshown(&o);
        let saved = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: the save is refused: {e}"));
        let styles = part(&saved.bytes, "styles.xml");
        assert!(!styles.contains("draw:fill-image"), "{what}: the definition is gone: {styles}");
        assert!(!has_part(&saved.bytes, "Pictures/bricks.png"), "{what}: the picture is gone");
    }
}
