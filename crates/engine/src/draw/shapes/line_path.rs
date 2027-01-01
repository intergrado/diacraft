//! How the new line of a connector's master gets its path, and the drop that makes a picture of a master (a tile of the Shapes window, a sheet of a stencil).

use diacraft_doc::Document;

use super::{DropInfo, apply_membership, drop_by};
use crate::draw::Problem;
use crate::draw::drop_scale::Follow;
use crate::stencil::{self, MasterSpec, Way};

/// How the new line of a connector's master gets its path. A master whose line is a figure drawn along it (`Fixed1D`) is routed by neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinePath {
    /// The drop routes the line, as any connector on a page is routed: a long level or upright line between two free places steps.
    Routed,
    /// What a picture of the master shows. A level or upright path is kept as the master holds it, and no route is made for it: the route of a long one steps. A slanted path is routed as
    /// any drop routes it: a straight slant would promise a line that a drop does not give.
    ForAPicture,
}

/// Whether a drop of `spec` routes its line: a connector's master that is no figure drawn along a line.
pub fn routes_on_drop(spec: &MasterSpec) -> bool {
    spec.is_connector() && !spec.is_fixed_1d()
}

/// Drops `spec` for a picture of it, centred on `at` in drawing units: a connector's master whose own path is level or upright keeps it and no route is made for it, while a drop on a page
/// routes it. A master whose own path is slanted is routed as that drop routes it.
/// `stencil` is the stencil the master is listed in, whose differences the instance takes. A rule that a command runs round a drop (a list that fills
/// itself, a report) is not run here: use it for a master that [`routes_on_drop`].
pub fn drop_for_picture(doc: &mut Document, page: u32, spec: &MasterSpec, stencil: Option<&str>, at: (f64, f64)) -> Result<DropInfo, Problem> {
    let info = drop_by(doc, page, (spec, stencil), at, 0, (Follow::Page, LinePath::ForAPicture), Way::ByIds)?;
    if let Some(named) = stencil.and_then(stencil::named_stencil) {
        apply_membership(doc, page, info.id, named.id, spec)?;
    }
    Ok(info)
}
