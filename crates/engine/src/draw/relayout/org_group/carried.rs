//! A position's picture taken off it before a change of master makes its members again, and put on it once its master has changed.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, ShapeRef};

use crate::draw::Problem;
use crate::draw::relayout::org_picture;

/// A position's picture taken off it by [`take_picture`], to be put on it again by [`carry_picture`] once its master has changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    /// The picture: the very `ForeignData` the old `frame` or the single shape held, so that its bytes stay one picture in the drawing.
    pub foreign: Arc<ForeignData>,
    /// Whether Hide Picture had hidden it.
    pub hidden: bool,
    /// The part the relationship ids of the picture belong to ([`diacraft_doc::Shape::rel_source`]), where the shape that held it said one: a copied page's.
    pub rel_source: Option<Arc<str>>,
}

/// Where [`carry_picture`] put a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    /// On the new `frame`, or on a position of the single form itself (the square): drawn, or hidden as it was.
    Placed,
    /// On a `frame` of zero size (the Vacancy's): kept, and nothing of it drawn.
    Held,
    /// Nowhere: the position has no `frame` (Compact's), so the picture is not kept.
    Dropped,
}

/// Takes the picture off the position `at` of `page` before a change of master makes its members again (Change Position Type and Change Family): the
/// `frame` member's picture, or a single-form position's own, with its box, its text block's cells and the hidden flag, so that the shape is again one a
/// change of master takes. `None`, with nothing changed, for a position that holds no picture.
pub fn take_picture(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<Option<Carried>, Problem> {
    let taken = org_picture::take(doc, page, at, false)?;
    Ok(taken.and_then(|taken| Some(Carried { foreign: taken.picture?, hidden: taken.hidden, rel_source: taken.rel_source })))
}

/// Puts a picture that [`take_picture`] took on the position `to_at` of `page`, once its master has changed: on its `frame` member, or on a
/// single-form position, hidden as it was; on a `frame` of zero size it is kept and not drawn ([`Carry::Held`]); a position with no `frame` keeps no picture
/// ([`Carry::Dropped`]) and is left as it was.
pub fn carry_picture(doc: &mut Document, page: u32, from: &Carried, to_at: &ShapeRef) -> Result<Carry, Problem> {
    let part = from.rel_source.as_deref();
    Ok(match org_picture::put(doc, page, to_at, Arc::clone(&from.foreign), from.hidden, part)? {
        org_picture::Put::Placed => Carry::Placed,
        org_picture::Put::Held => Carry::Held,
        org_picture::Put::NoFrame => Carry::Dropped,
    })
}
