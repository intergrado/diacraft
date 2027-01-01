//! Shapes that glide to where a layout, or a command like it, put them, and a view that glides to where the Pan & Zoom pane sent it.
//!
//! **The drawing is the new one from the start.** A glide is painted by the window alone: a click, a key, a save or a command in the middle of one finds the shapes where they are, and
//! ends it. A command of [`drive`] sets shapes on their way when a person ran it, **Enable transitions** is on and the system tells of no wish for less movement ([`wish`]).
//!
//! What is painted is the page in parts (`render_worker/apart.rs`): the page without the shapes on their way, and over it the shapes from one picture, each way with one step. A shape that
//! does more than move, and a connector laid anew, fades from its old look to the new. The parts come from the worker that draws the page, and the page's own picture is asked for once they
//! are here. Parts that are late, and a page too large for them ([`pace`]), leave the shapes to jump. Of the windows that stand side by side only the one in front glides.

mod change;
mod drive;
mod frame;
mod moves;
pub(crate) mod pace;
mod paint;
mod shapes_glide;
mod view_glide;
mod wish;

use shapes_glide::ShapesGlide;
use view_glide::ViewGlide;
use wish::Wish;

use crate::canvas::view::View;

/// What is on its way in the drawing area, and whether anything may be.
#[derive(Default)]
pub(crate) struct GlideState {
    /// The shapes on their way: awaited from the command on, and painted once their pictures are here.
    shapes: Option<ShapesGlide>,
    /// The view on its way.
    view: Option<ViewGlide>,
    /// The page and the view it was painted by when a press or a key of this frame ended its glide: a press or a key that sends the view on goes on from there.
    left_at: Option<(u32, View)>,
    /// The number of shapes whose pictures came too late: as many or more jump at once from then on, with no wait. It is at least 2, so that one shape always tries. A glide that sets out
    /// is one of fewer shapes and came in time, and the number is forgotten: the machine may have been busy for a second. A window that starts anew knows of none.
    late_from: Option<usize>,
    /// What the system says of the person's wish for less movement.
    wish: Wish,
    /// A window that glides only when it is asked to: a test's, whose clock stands still.
    pub(crate) asleep: bool,
}

impl GlideState {
    /// Whether shapes are on their way, or wait to set out: the marks of the selection are not painted meanwhile, since they stand at the new places.
    pub(crate) fn holds_marks(&self) -> bool {
        self.shapes.is_some()
    }

    /// Whether anything is on its way.
    pub(crate) fn is_on(&self) -> bool {
        self.shapes.is_some() || self.view.is_some()
    }
}
