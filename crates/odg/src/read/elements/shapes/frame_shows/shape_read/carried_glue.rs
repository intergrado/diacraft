//! The glue that DiaCraft's data says of a shape: the cells of its ends, and the rows for the page's connections.

use super::super::shape_state::ShapeRead;
use super::super::{CONNECT_ITEMS, glue_carried_ends};
use crate::error::OdgError;
use crate::ext::payload::Glue;
use crate::read::Reader;

/// Keeps the glue that DiaCraft's data says of the shape, for the page to take once it is numbered.
pub(super) fn keep_connects(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, glue: Vec<Glue>) -> Result<(), OdgError> {
    for end in glue {
        r.take_items(CONNECT_ITEMS)?;
        state.sc.glued.push(end.connect(state.shape.id));
    }
    Ok(())
}

/// The ends that DiaCraft's data glues, `carried`: their cells, and a row of the page's connections for each.
pub(super) fn glue_as_carried(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, carried: Vec<Glue>) -> Result<(), OdgError> {
    if !carried.is_empty() {
        glue_carried_ends(r, &mut state.sheet, &carried, state.sc.modelled_ids());
    }
    keep_connects(r, state, carried)
}
