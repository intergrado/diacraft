//! The drop of a built-in master by who asks for it: a person, or DiaCraft for something it makes.

use diacraft_doc::Document;

use super::{DropInfo, LinePath, drop_by};
use crate::draw::Problem;
use crate::draw::drop_scale::Follow;
use crate::stencil::{self, MasterSpec, Way};

/// [`super::drop_shape_following`] for a drop from the stencil `stencil` (the master's home when `None`), of the drawing's master with the `BaseID` of `spec`, also one that a person changed: a
/// drop that DiaCraft makes by itself. A person's is [`drop_picked`].
pub(crate) fn drop_shape_from(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
    follow: Follow,
    stencil: Option<&str>,
) -> Result<DropInfo, Problem> {
    drop_asked(doc, page, (spec, stencil), at, above, follow, Way::ByIds)
}

/// [`drop_shape_from`] for a master that a person picked (`docs/commands/stencils.md`): a copy of it that a person changed stays as it is, and the stencil's master comes beside it. A
/// master of the person's own that is ticked to be matched by this name is dropped in its place, as from the Document Stencil.
pub(crate) fn drop_picked(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
    follow: Follow,
    stencil: Option<&str>,
) -> Result<DropInfo, Problem> {
    drop_asked(doc, page, (spec, stencil), at, above, follow, Way::Dropped)
}

/// [`drop_picked`] or [`drop_shape_from`], as `way` says.
pub(crate) fn drop_asked(
    doc: &mut Document,
    page: u32,
    (spec, stencil): (&MasterSpec, Option<&str>),
    at: (f64, f64),
    above: u32,
    follow: Follow,
    way: Way,
) -> Result<DropInfo, Problem> {
    match stencil::own_named(doc, spec).filter(|_| way == Way::Dropped) {
        Some(own) => stencil::drop_own(doc, page, own, at, above, follow).map(|done| done.info),
        None => {
            if follow != Follow::Never {
                // The first dimension of a page brings the page default that its own number is written by.
                stencil::hooks::join_page_default(doc, page, spec.id, stencil)?;
            }
            drop_by(doc, page, (spec, stencil), at, above, (follow, LinePath::Routed), way)
        }
    }
}
