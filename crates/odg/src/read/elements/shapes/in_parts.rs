//! The shapes at the top level of a page in a read in parts ([`crate::read::parts`]): each is taken off the page once nothing more is put on it, and its outline stays.

use std::sync::Arc;

use diacraft_container::xml::El;

use super::level_read::{LevelIn, LevelOut, build_child};
use super::{Kindof, Numbered, Scope, page_read};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::parts::Weight;

/// Builds the shape `child` of a page, once the one before it has been taken. (Its stack is no part of what each level of the groups takes.)
#[inline(never)]
pub(super) fn build<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    shape: (Kindof, Numbered),
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    take_last(r, input.sc, out)?;
    let (start, held) = (r.child_start(), r.shapes_held());
    build_child(r, child, parent, shape, input, out)?;
    out.whole = Some(Weight { items: r.let_go_since(start), shapes: r.shapes_held().saturating_sub(held) });
    Ok(())
}

/// All children of the page have been read: takes the last shape, and says that there is no other. (Its stack is no part of that either.)
#[inline(never)]
pub(super) fn page_ends(r: &mut Reader, sc: &mut Scope<'_, '_>, out: &mut LevelOut) -> Result<(), OdgError> {
    take_last(r, sc, out)?;
    let Some(mut taking) = r.scope.taking().take() else { return Ok(()) };
    let ended = taking.page_ends(r, &sc.index);
    *r.scope.taking() = Some(taking);
    ended
}

/// Takes the shape that the page's list ends with, when it is there whole: what stands after a shape in a hyperlink is put on the shape, so it is taken when the next one comes. A deleted-member marker
/// stays on the page.
fn take_last(r: &mut Reader, sc: &mut Scope<'_, '_>, out: &mut LevelOut) -> Result<(), OdgError> {
    let Some(weight) = out.whole.take() else { return Ok(()) };
    let Some(built) = out.shapes.last_mut().filter(|built| !built.shape.del) else { return Ok(()) };
    let shape = page_read::as_on_the_page(r, sc, Arc::new(std::mem::take(&mut built.shape)))?;
    let Some(mut taking) = r.scope.taking().take() else { return Ok(()) };
    let outline = taking.take(r, shape, weight, &sc.index);
    *r.scope.taking() = Some(taking);
    built.shape = outline?;
    Ok(())
}
