use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs, Rel, VsdxHeld};

use super::super::refusal::{NotBrought, Refusal};
use super::super::rows::Rows;
use super::pictures_shown;

const PART: &str = "/m/master1.xml";
const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

fn media(bytes: &[u8]) -> Arc<Media> {
    Arc::new(Media { part: Arc::from("/m/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

/// Foreign data with the attributes `attrs`, that names the relationship `id` and shows `picture`.
fn foreign(attrs: &[(&str, &str)], id: Option<&str>, picture: Option<&Arc<Media>>) -> Arc<ForeignData> {
    Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        rel_id: id.map(Arc::from),
        picture: picture.map(Arc::clone),
        ..ForeignData::default()
    })
}

/// The rows of a file whose master part has the relationships `rels`: `(Id, last word of the type, external)`.
fn rows(rels: &[(&str, &str, bool)]) -> Rows {
    let mut doc = Document::new_blank();
    let rels = rels
        .iter()
        .map(|(id, kind, external)| Rel {
            source: Arc::from(PART),
            id: Arc::from(*id),
            kind: Arc::from(format!("{KIND}{kind}").as_str()),
            target: Arc::from("anywhere"),
            external: *external,
        })
        .collect();
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
    let mut out = Rows::default();
    out.read(&doc);
    out
}

#[test]
fn a_picture_is_brought_and_everything_else_is_refused_for_what_it_is() {
    let png = media(b"a picture");
    let bitmap = [("ForeignType", "Bitmap")];
    let object = [("ForeignType", "Object"), ("ObjectType", "33280")];
    let control = [("ForeignType", "Object"), ("ObjectType", "33792")];
    let rows = rows(&[
        ("rIdImage", "image", false),
        ("rIdWeb", "image", true),
        ("rIdOle", "oleObject", false),
        ("rIdActive", "control", false),
        ("rIdChart", "chart", false),
    ]);
    let cases = [
        ("a picture the model says all of", foreign(&bitmap, Some("rId9"), Some(&png)), Ok(1)),
        ("a picture whose row is spelt in another way", foreign(&bitmap, Some("rIdImage"), Some(&png)), Ok(1)),
        ("a picture with no relationship", foreign(&bitmap, None, Some(&png)), Ok(1)),
        ("foreign data that names and shows nothing", foreign(&bitmap, None, None), Ok(0)),
        ("a picture whose part is missing", foreign(&bitmap, Some("rId9"), None), Err(NotBrought::Unreadable)),
        ("a picture at a web address", foreign(&bitmap, Some("rIdWeb"), None), Err(NotBrought::Outside)),
        ("a part that is no picture", foreign(&bitmap, Some("rIdChart"), None), Err(NotBrought::Other)),
        ("a part that is no picture, shown by one", foreign(&bitmap, Some("rIdChart"), Some(&png)), Err(NotBrought::Other)),
        ("an object with the picture that stands for it", foreign(&object, Some("rIdOle"), Some(&png)), Err(NotBrought::Object)),
        ("an object told by its type alone", foreign(&object, Some("rId9"), Some(&png)), Err(NotBrought::Object)),
        ("an object told by its row alone", foreign(&bitmap, Some("rIdOle"), Some(&png)), Err(NotBrought::Object)),
        ("a control told by its bits", foreign(&control, Some("rIdOle"), Some(&png)), Err(NotBrought::Control)),
        ("a control told by its row", foreign(&bitmap, Some("rIdActive"), Some(&png)), Err(NotBrought::Control)),
    ];
    for (what, data, expected) in cases {
        let got = pictures_shown(&rows, Some(PART), &[data], 0);
        match expected {
            Ok(count) => assert_eq!(got.map(|shown| shown.len()), Ok(count), "{what}"),
            Err(part) => assert_eq!(got, Err(Refusal::Holds(part, 1)), "{what}"),
        }
    }
}

#[test]
fn a_picture_many_shapes_show_is_given_once_and_the_order_is_theirs() {
    let (one, two) = (media(b"one"), media(b"two"));
    let foreigns: Vec<_> = [&two, &one, &two, &one, &one].into_iter().map(|m| foreign(&[], None, Some(m))).collect();
    let shown = pictures_shown(&Rows::default(), None, &foreigns, 0).unwrap();
    assert_eq!(shown.len(), 2);
    assert!(Arc::ptr_eq(&shown[0], &two) && Arc::ptr_eq(&shown[1], &one));
}

#[test]
fn of_many_things_that_are_not_brought_the_object_is_named_with_how_many_there_are() {
    let png = media(b"a picture");
    let object = foreign(&[("ForeignType", "Object")], Some("rId1"), Some(&png));
    let control = foreign(&[("ForeignType", "Object"), ("ObjectType", "1024")], Some("rId2"), Some(&png));
    let missing = foreign(&[("ForeignType", "Bitmap")], Some("rId3"), None);
    let picture = foreign(&[("ForeignType", "Bitmap")], Some("rId4"), Some(&png));
    let held = |foreigns: &[&Arc<ForeignData>], others| {
        let foreigns: Vec<_> = foreigns.iter().map(|f| Arc::clone(f)).collect();
        pictures_shown(&Rows::default(), Some(PART), &foreigns, others).unwrap_err()
    };
    assert_eq!(held(&[&missing, &control, &object, &picture, &object], 4), Refusal::Holds(NotBrought::Object, 2));
    assert_eq!(held(&[&missing, &control, &picture], 4), Refusal::Holds(NotBrought::Control, 1));
    assert_eq!(held(&[&missing, &picture], 4), Refusal::Holds(NotBrought::Other, 4));
    assert_eq!(held(&[&missing, &picture, &missing], 0), Refusal::Holds(NotBrought::Unreadable, 2));
}

#[test]
fn a_picture_over_the_limits_is_refused_in_words() {
    // The header of a PNG of 60,000 by 60,000 pixels, which no reader of pictures is asked to open.
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend_from_slice(&60_000_u32.to_be_bytes());
    png.extend_from_slice(&60_000_u32.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0]);
    let refused = pictures_shown(&Rows::default(), None, &[foreign(&[], None, Some(&media(&png)))], 0).unwrap_err();
    let Refusal::Picture(words) = refused else { panic!("{refused:?}") };
    assert!(words.contains("60000 by 60000 pixels"), "{words}");
    // More bytes than a picture may have.
    let heavy = usize::try_from(crate::draw::pictures::MAX_PICTURE_BYTES).unwrap() + 1;
    let shown = pictures_shown(&Rows::default(), None, &[foreign(&[], None, Some(&media(&vec![0; heavy])))], 0);
    // Not `unwrap_err`, which would print the bytes of a picture that was taken.
    let Err(Refusal::Picture(words)) = shown else { panic!("the picture was not refused for its size") };
    assert!(words.contains("64 MiB"), "{words}");
}

/// The words name what is refused, and say "a picture" for a picture alone.
#[test]
fn the_words_name_what_is_not_brought() {
    for (part, one, many) in [
        (NotBrought::Object, "an object of another program", "3 objects of other programs"),
        (NotBrought::Control, "a control", "3 controls"),
        (NotBrought::Other, "a part of the stencil's file that is no picture", "3 times to parts of the stencil's file"),
        (NotBrought::Outside, "kept outside the stencil's file", "3 pictures that are kept outside"),
        (NotBrought::Unreadable, "missing from the stencil's file", "3 pictures that are missing"),
    ] {
        let (single, several) = (Refusal::Holds(part, 1).to_string(), Refusal::Holds(part, 3).to_string());
        assert!(single.contains(one), "{single}");
        assert!(several.contains(many), "{several}");
    }
    assert!(!Refusal::Holds(NotBrought::Object, 1).to_string().contains("picture"));
    assert!(!Refusal::Holds(NotBrought::Control, 1).to_string().contains("picture"));
}
