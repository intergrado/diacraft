//! One stencil's picture drawn one way, by the engine's sheet of a stencil (`contact_sheet`): the masters the Shapes window lists, each with its name
//! under it, on a transparent ground.

use diacraft_engine::Session;
use diacraft_engine::stencil::Units;
use diacraft_engine::stencil::contact_sheet::{self, MADE_AT, SheetOptions};
use diacraft_help::sheet::{SCALE, Step};
use diacraft_render::Renderer;
use diacraft_render::export::unpremultiply;

/// A picture drawn.
pub(super) struct Drawing {
    pub(super) width: u32,
    pub(super) height: u32,
    /// The pixels in straight alpha, four bytes each, row after row.
    pub(super) rgba: Vec<u8>,
    /// The master of each tile, in order.
    pub(super) tiles: Vec<String>,
    /// The masters whose tile is an empty frame, and why.
    pub(super) skipped: Vec<(String, String)>,
}

/// How many shapes a picture of the stencil `stencil` has.
pub(super) fn shapes(stencil: &str) -> Result<usize, String> {
    contact_sheet::shapes_of(&mut session(), stencil).map_err(|problem| format!("{stencil}: {}", problem.message))
}

/// The picture of the stencil `stencil` drawn `step`'s way.
pub(super) fn drawing(stencil: &str, step: Step, renderer: &mut Renderer) -> Result<Drawing, String> {
    let options = SheetOptions { columns: step.columns, tile: step.tile, names: true, scale: f64::from(SCALE), units: Units::Us, paper: None };
    let sheet = contact_sheet::draw(&mut session(), stencil, renderer, &options).map_err(|problem| problem.message)?;
    Ok(Drawing {
        width: sheet.picture.width,
        height: sheet.picture.height,
        rgba: unpremultiply(&sheet.picture.rgba_premul),
        tiles: sheet.tiles.into_iter().map(|tile| tile.master).collect(),
        skipped: sheet.skipped.into_iter().map(|skipped| (skipped.master, skipped.why)).collect(),
    })
}

/// A session of its own, whose clock stands where the pictures of the templates stand: a calendar is the same every day.
fn session() -> Session {
    let mut session = Session::new();
    session.pin_clock(Some(MADE_AT));
    session
}
