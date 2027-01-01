//! The drawing whose masters are compared with one that a copy would add: its pictures, and what its file says of them.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs};
use diacraft_vsdx::picture_attributes_as_saved;

use super::super::rows::{LeadsTo, Rows};
use super::super::without;
use crate::draw::Pictures;

/// The attribute that a save gives a bitmap which names none.
const GIVEN: &str = "CompressionType";

/// The drawing whose masters are compared, and the master of it that is looked at.
pub(in crate::stencil::store::bring) struct Drawing<'a> {
    pub(in crate::stencil::store::bring) doc: &'a Document,
    /// The name of the part of the master looked at, whose relationships its shapes name.
    pub(in crate::stencil::store::bring) part: Option<Arc<str>>,
    /// The pictures of the drawing, where the copy has read them: the bytes of each are then read once, however many masters show it.
    pub(in crate::stencil::store::bring) pictures: &'a mut Option<Pictures>,
    /// The relationships of the drawing's own file, read when a picture is first looked at.
    pub(in crate::stencil::store::bring) rows: &'a mut Rows,
}

impl Drawing<'_> {
    /// Whether `held`, of the drawing, which shows `own`, shows and says the same as `wanted`, which shows `other`.
    pub(super) fn same_picture(&mut self, (held, own): (&ForeignData, &Arc<Media>), (wanted, other): (&ForeignData, &Arc<Media>)) -> bool {
        self.same_attributes(held, wanted, own)
            && (wanted.is_object() || !self.is_a_stand_in(held))
            && self.pictures.as_mut().map_or_else(|| own.bytes == other.bytes, |pictures| pictures.are_one(own, other))
    }

    /// Whether the two say the same of the picture `own` once a save has given each the `CompressionType` it lacks. One that the bytes do not have stays what
    /// the master says.
    fn same_attributes(&self, held: &ForeignData, wanted: &ForeignData, own: &Arc<Media>) -> bool {
        if held.attrs == wanted.attrs {
            return true;
        }
        let saved = |data: &ForeignData| picture_attributes_as_saved(self.doc, &data.attrs, own);
        let (held, wanted) = (saved(held), saved(wanted));
        let rest = |attrs: &RawAttrs| without(attrs, &[GIVEN]);
        held.get(GIVEN) == wanted.get(GIVEN) && rest(&held) == rest(&wanted)
    }

    /// Whether the relationship `held` names leads to an object, or to another part that is no picture: what it shows only stands for that, whatever its `ForeignType` says.
    fn is_a_stand_in(&mut self, held: &ForeignData) -> bool {
        let Some((part, id)) = self.part.as_deref().zip(held.rel_id.as_deref()) else { return false };
        self.rows.read(self.doc);
        self.rows.find(part, id).is_some_and(|leads| leads != LeadsTo::Picture)
    }
}
