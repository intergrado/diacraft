//! **One picture in the place of another after a save**, over the saves into one `.vsdx`: the file holds the last picture, and nothing of the one before. No command changes the picture of a
//! picture's shape, so the first shape is deleted and the next picture is put where it stood; and the shape gets the other picture in one edit, as Change Picture gives a position one.

use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RawAttrs};
use serde_json::json;

use super::{Desk, Kind, a_box_on_the_page, assert_nothing};

/// The pairs, the picture before first.
const PAIRS: [(Kind, Kind); 7] = [
    (Kind::Svg, Kind::OtherSvg),
    (Kind::Svg, Kind::Png),
    (Kind::Png, Kind::Svg),
    (Kind::Webp, Kind::Png),
    (Kind::Png, Kind::Webp),
    (Kind::Svg, Kind::Webp),
    (Kind::Webp, Kind::Svg),
];

/// Gives the shape `id` of the first page the picture `kind`, in one edit.
fn give(desk: &mut Desk, id: u32, kind: Kind) {
    let (media, bytes) = kind.picture();
    desk.s
        .edit("Change Picture", |doc| {
            let mut page = (**doc.pages.get(0).unwrap()).clone();
            let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
            let mut shape = (**page.shapes.get(at).unwrap()).clone();
            let picture = Media { part: Arc::from("media/image77"), content_type: Arc::from(media), bytes: Arc::from(bytes) };
            let attrs = RawAttrs::from_pairs([("ForeignType", "Bitmap")]);
            shape.foreign = Some(Arc::new(ForeignData { attrs, picture: Some(Arc::new(picture)), ..ForeignData::default() }));
            page.shapes.set(at, Arc::new(shape)).unwrap();
            doc.pages.set(0, Arc::new(page)).unwrap();
            Ok(())
        })
        .unwrap();
}

/// Every pair, exchanged by `change`, which gets the first shape's `ID`; then a save and four more. Notes each part that still holds the picture before, or the PNG that stood for it.
fn exchanged(change: impl Fn(&mut Desk, u32, Kind)) -> Vec<String> {
    let mut found = Vec::new();
    for (from, to) in PAIRS {
        let (mut desk, id) = Desk::saved_with(format!("{from:?} to {to:?}"), from);
        let mut before = desk.media();
        before.push(from.picture().1);
        change(&mut desk, id, to);
        for number in 0..=super::SAVES {
            let said = format!("save {number}");
            desk.save(&said, &[to.picture()], 1);
            let left: Vec<String> = desk.parts().into_iter().filter(|(_, bytes)| before.contains(bytes)).map(|(name, _)| name).collect();
            if !left.is_empty() {
                desk.note(&said, &format!("{left:?} still hold the picture before"));
            }
            a_box_on_the_page(&mut desk, number);
        }
        found.extend(desk.ended());
    }
    found
}

#[test]
fn a_picture_put_in_the_place_of_a_deleted_one_is_the_only_one_of_every_later_file() {
    assert_nothing(&exchanged(|desk, id, to| {
        desk.run("shape.delete", json!({ "ids": [id] }));
        desk.put(to, 1, 3.0);
    }));
}

#[test]
fn another_picture_of_the_same_shape_is_the_only_one_of_every_later_file() {
    assert_nothing(&exchanged(give));
}

/// Undo takes the shape back to its first picture, and the file with it.
#[test]
fn the_picture_before_is_back_after_the_undo_of_an_exchange() {
    let mut found = Vec::new();
    for (from, to) in PAIRS {
        let (mut desk, id) = Desk::saved_with(format!("{from:?} to {to:?} and back"), from);
        give(&mut desk, id, to);
        desk.save("with the other picture", &[to.picture()], 1);
        desk.run("edit.undo", json!({}));
        desk.save("after the undo", &[from.picture()], 1);
        desk.four_saves(&[from.picture()], 1, a_box_on_the_page);
        found.extend(desk.ended());
    }
    assert_nothing(&found);
}
