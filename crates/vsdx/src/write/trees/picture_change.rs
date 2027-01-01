//! What a shape's `ForeignData` of the drawing is to a save into the file beside the file's: the same, another picture written where the file's stands, or a change this writer does not make.
//!
//! **Another picture** keeps the shape's element, with whatever another program wrote in it, and changes only its `ForeignData`: its row is made by `page_rows::Plan::dress_new_pictures`, the part that no
//! row names any more goes with its relationship (`picture_rows::Plan::drop_unnamed_rows`).

use diacraft_doc::ForeignData;
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::patch::{after_last, is_ours};

use super::build::{foreign_el, with_prefix};
use crate::ns::Scope;
use crate::write::{R, WriteError};

/// What the drawing's `ForeignData` of a shape is beside the file's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum PictureChange {
    /// It shows what the file's does: the file's element stands.
    Same,
    /// Another picture of the drawing in the place of the file's, or where the file's shape had none.
    Exchanged,
    /// A change this writer does not make.
    Refused,
}

/// What `now`, the drawing's, is beside `base`, the file's. **Another picture** is one with its bytes, of a shape that shows a picture through a row (or had none): an embedded object or ink, and a
/// picture that the file names by a link (its bytes are not held), are not exchanged.
pub(in crate::write) fn picture_change(base: Option<&ForeignData>, now: Option<&ForeignData>) -> PictureChange {
    if shows_the_same(base, now) {
        PictureChange::Same
    } else if now.is_some_and(is_a_picture) && base.is_none_or(is_a_picture) {
        PictureChange::Exchanged
    } else {
        PictureChange::Refused
    }
}

/// Writes into the shape's element `el`, inside which `sc` is the scope, what `now` says when it shows another picture than `base`; a picture that no row of the part names yet is refused with the rest.
pub(in crate::write) fn patch_picture(el: &mut El, sc: &Scope, base: Option<&ForeignData>, now: Option<&ForeignData>) -> R<()> {
    match (picture_change(base, now), now) {
        (PictureChange::Same, _) => Ok(()),
        (PictureChange::Exchanged, Some(now)) if now.rel_id.is_some() => write_foreign(el, sc, now),
        _ => Err(WriteError::Unsupported("a change to the picture of a shape")),
    }
}

/// Puts the element of `now` in the place of the shape's `ForeignData`, or where the writer makes one when it has none.
fn write_foreign(el: &mut El, sc: &Scope, now: &ForeignData) -> R<()> {
    let mut made = foreign_el(now)?;
    with_prefix(&mut made, el.prefix().to_owned().as_str());
    let at = el.children.iter().position(|node| matches!(node, Node::El(e) if is_ours(e, &sc.enter(e), "ForeignData")));
    match at {
        Some(at) => {
            if let Some(node) = el.children.get_mut(at) {
                *node = Node::El(made);
            }
        }
        None => {
            let at = after_last(&el.children, &["Cell", "Section", "Text", "Data1", "Data2", "Data3"]);
            el.children.insert(at, Node::El(made));
        }
    }
    Ok(())
}

/// Whether `data` shows a picture by its bytes that is not an embedded object's or ink's.
fn is_a_picture(data: &ForeignData) -> bool {
    data.picture.is_some() && !matches!(data.attr("ForeignType"), Some("Object" | "Ink"))
}

/// **Whether the drawing's `ForeignData` shows what the file's does**, so that the file's element stands as it is: the two are the same, or they hold the same text, unknown nodes and
/// data of other formats, and either
///
/// * **show one picture**, where the file's names a relationship: the same bytes, of the same type, with the same attributes once a writer gives a picture of its type its `CompressionType`
///   (`picture_shown::with_compression`). **The relationship and the part's name are the file's**, as a page's `Rel` is (`patch_pages`): a picture the drawing holds by its bytes (one inserted from a file,
///   or a new drawing's) names none, and one the drawing read from an earlier file names that file's, while the file a model writer made gives each the relationship and the part it numbers, and the
///   `CompressionType`;
/// * or are **one embedded object**: the same attributes and the same relationship, which names the object, and a fallback picture of the same bytes and type, whatever the name of its part (the
///   `.odg` a VSDX object crossed holds its picture as the object's replacement, and the file the model writer made from that drawing as a picture of the package's).
///
/// A picture of other bytes or of another type, an object that names another relationship, and a `ForeignData` that shows no picture and is not the same are a change ([`picture_change`]).
fn shows_the_same(base: Option<&ForeignData>, now: Option<&ForeignData>) -> bool {
    let (base, now) = match (base, now) {
        (None, None) => return true,
        (Some(base), Some(now)) => (base, now),
        _ => return false,
    };
    if base == now {
        return true;
    }
    let (Some(shown), Some(held), Some(file_rel)) = (&now.picture, &base.picture, &base.rel_id) else { return false };
    let kind = crate::write::from_model::picture_shown::picture_content_type(shown);
    let same_rest = shown.bytes == held.bytes
        && kind == crate::write::from_model::picture_shown::picture_content_type(held)
        && now.text == base.text
        && now.passthrough == base.passthrough
        && now.ext == base.ext;
    if matches!(now.attr("ForeignType"), Some("Object" | "Ink")) {
        return same_rest && now.rel_id.as_ref() == Some(file_rel) && now.attrs == base.attrs;
    }
    same_rest && crate::write::from_model::picture_shown::with_compression(&now.attrs, &kind) == base.attrs
}
