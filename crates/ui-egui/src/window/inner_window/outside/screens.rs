//! The screens of the desktop: whether a window can still be taken hold of on them, and where there is room beside the program's window.

use egui::{Pos2, Rect, Vec2, pos2, vec2};

use super::Stand;

/// The height of the strip at the top of a window that holds its title, in points.
const TITLE: f32 = 28.0;
/// How much of that strip has to lie on a screen for a person to take hold of it, in points.
const HOLD: Vec2 = vec2(40.0, 10.0);
/// The room left between the program's window and a window put beside it, and to the edges of a screen, in units of the desktop.
const MARGIN: f32 = 12.0;

/// The screens of the desktop, each a rectangle in the desktop's unit (`desk.rs`); none where the system did not say.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Screens(Vec<Rect>);

impl Screens {
    /// The screens `rects`, without those that have no size.
    pub fn new(rects: impl IntoIterator<Item = Rect>) -> Screens {
        Screens(rects.into_iter().filter(|r| r.is_finite() && r.is_positive()).collect())
    }

    /// Whether no screen is known.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a person can take hold of the title of a window that stands at `stand`. With no list of screens, or no place, it is taken to be so.
    pub fn reach(&self, stand: &Stand) -> bool {
        let Some(rect) = stand.rect().filter(|_| !self.is_empty()) else { return true };
        let title = rect.with_max_y(rect.top() + TITLE * stand.unit);
        self.0.iter().any(|screen| {
            let seen = screen.intersect(title);
            seen.width() >= HOLD.x * stand.unit && seen.height() >= HOLD.y * stand.unit
        })
    }

    /// Where a window `size` large (in units of the desktop) has room off the program's window `program`: beside it on its own screen, at the right or else at the left, or else
    /// on another screen. `None` where there is no such room.
    pub fn room_beside(&self, program: Rect, size: Vec2) -> Option<Pos2> {
        let home = self.0.iter().find(|screen| screen.contains(program.center()));
        let beside = home.and_then(|screen| {
            let top = program.top().min(screen.bottom() - size.y - MARGIN).max(screen.top());
            let right = pos2(program.right() + MARGIN, top);
            let left = pos2(program.left() - MARGIN - size.x, top);
            [right, left].into_iter().find(|at| screen.contains_rect(Rect::from_min_size(*at, size)))
        });
        beside.or_else(|| {
            let other = self.0.iter().filter(|screen| Some(*screen) != home && !screen.intersects(program.shrink(1.0)));
            other.map(|screen| screen.min + Vec2::splat(MARGIN)).find(|at| self.0.iter().any(|s| s.contains_rect(Rect::from_min_size(*at, size))))
        })
    }
}

/// The rectangle of a screen as the system lists it: its corner and size in pixels, and `scale`, how many pixels of it make a unit of the desktop. That is one, but on a Mac, where a unit
/// is a point (`desk.rs`), the pixels of a point of that screen.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn listed(at: (i32, i32), size: (u32, u32), scale: f64) -> Rect {
    let units = |pixels: f64| (pixels / scale) as f32;
    Rect::from_min_size(pos2(units(at.0.into()), units(at.1.into())), vec2(units(size.0.into()), units(size.1.into())))
}
