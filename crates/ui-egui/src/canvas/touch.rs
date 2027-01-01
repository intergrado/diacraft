//! Touch on the drawing and in the Shapes window: what one finger, two fingers and a held finger do.
//!
//! A finger on the bare drawing area or on a master of the Shapes window is the window's own: its touch and the pointer events the system makes of it never reach
//! egui. The window turns a drag of a thing into a mouse drag of it (`mouse.rs`), and does the rest itself: the page moved and zoomed, the taps and the hold
//! (`act.rs`). **A finger on anything else, a button, a menu, a dialog, the text being edited, is egui's as a mouse's click is.** A mouse, a trackpad and a pen the
//! system sends as a mouse are not looked at here.

mod act;
mod fingers;
mod mouse;
mod route;

pub(crate) use act::hold_keyboard;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use egui::{Event, LayerId, Pos2, Rect, Vec2};

use self::fingers::Fingers;

/// How long a finger may be down and still be a tap, and from how long it is a hold.
pub(crate) const TAP_TIME: Duration = Duration::from_millis(500);
/// How far a finger may move and still be a tap or a hold, in points.
pub(crate) const SLOP: f32 = 10.0;
/// How far from its middle a finger finds what can be pressed on the drawing, in points.
pub(crate) const REACH: f32 = 22.0;
/// How much farther than a mouse a finger finds a line, in points.
pub(crate) const LINE_SPARE: f32 = 6.0;

/// The most fingers kept track of at once, and the most things waiting to be done: a burst of touches can take no more memory than this.
const MOST_FINGERS: usize = 16;
const MOST_ACTIONS: usize = 256;

/// Where a finger came down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// On the bare drawing area.
    Canvas,
    /// On the tile of the master whose key this is.
    Tile(String),
}

/// What waits for the frame: things that change the view or the drawing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Act {
    /// The page follows the finger.
    Pan(Vec2),
    /// Two fingers: the point between them went from `from` to `to`, their spread grew by `factor`.
    Pinch {
        from: Pos2,
        to: Pos2,
        factor: f32,
    },
    /// The list of masters is scrolled to `offset`.
    ScrollTiles(f32),
    /// The master of the tile whose key this is goes to the middle of the page.
    AddAtMiddle(String),
    Tap(Pos2),
    Hold(Pos2),
    /// A finger tapped a shape while another rested on `held`.
    HeldTap {
        held: Pos2,
        at: Pos2,
    },
    /// The master of the tile whose key this is is dropped where another finger tapped the page.
    DropAt {
        key: String,
        at: Pos2,
    },
    /// The strip's down arrow: the menu of the shapes selected.
    StripMenu,
}

/// A master's tile as the last frame drew it: what part of it shows, the layer it is in and the master's key.
struct TileHit {
    rect: Rect,
    layer: LayerId,
    key: String,
}

/// The touch state of the window.
#[derive(Default)]
pub(crate) struct TouchState {
    fingers: Fingers,
    /// The ids of the fingers whose events never reach egui, and of those that do.
    mine: Vec<u64>,
    theirs: Vec<u64>,
    /// Where the first finger of the gesture came down.
    target: Option<Target>,
    /// What the one finger's drag is.
    drag: Option<mouse::Drag>,
    /// The pointer events still to be given to egui, a list for each frame to come.
    mouse: VecDeque<Vec<Event>>,
    /// What still waits for the frame.
    acts: VecDeque<Act>,
    /// The drawing area of the last frame, and that frame.
    canvas: Option<(Rect, u64)>,
    /// The tiles of the Shapes window as the last frame drew them.
    tiles: Vec<TileHit>,
    tiles_pass: u64,
    /// How far the list of masters is scrolled.
    pub(crate) gallery_offset: f32,
    /// A finger was the last to be used: the arrows of the shape selected stay up.
    in_use: bool,
    /// Set while lifting a finger will open the text of a shape, so that the browser can raise the keyboard of a phone inside the touch itself.
    keyboard: Arc<AtomicBool>,
}

impl TouchState {
    /// Whether a finger was the last to be used.
    pub(crate) fn in_use(&self) -> bool {
        self.in_use
    }

    /// Whether a finger that egui takes is down: on a button, a menu or a list, where its press is egui's as a mouse's is.
    pub(crate) fn finger_on_a_widget(&self) -> bool {
        !self.theirs.is_empty()
    }

    /// Whether a finger is down on the drawing, whose events never reach egui.
    pub(crate) fn finger_on_the_drawing(&self) -> bool {
        !self.mine.is_empty() && matches!(self.target, Some(Target::Canvas))
    }

    /// Whether a finger is down that began on the tile of a master.
    pub(crate) fn finger_on_a_tile(&self) -> bool {
        !self.mine.is_empty() && matches!(self.target, Some(Target::Tile(_)))
    }

    /// Asks for the menu the strip's down arrow opens.
    pub(crate) fn ask_strip_menu(&mut self) {
        self.act(Act::StripMenu);
    }

    fn act(&mut self, act: Act) {
        if self.acts.len() < MOST_ACTIONS {
            self.acts.push_back(act);
        }
    }

    /// Whether anything of a finger is still to be given to egui or done.
    fn pending(&self) -> bool {
        !self.mouse.is_empty() || !self.acts.is_empty()
    }

    /// Where the frame's drawing area is, which a finger on it is for.
    pub(crate) fn canvas_drawn(&mut self, area: Rect, pass: u64) {
        self.canvas = Some((area, pass));
    }

    /// A master's tile drawn in pass `pass`: what of it shows.
    pub(crate) fn tile_drawn(&mut self, pass: u64, rect: Rect, layer: LayerId, key: &str) {
        if self.tiles_pass != pass {
            self.tiles_pass = pass;
            self.tiles.clear();
        }
        if rect.is_positive() && self.tiles.len() < diacraft_engine::MAX_BATCH_STEPS {
            self.tiles.push(TileHit { rect, layer, key: key.to_owned() });
        }
    }

    /// The master whose tile shows as pressed, while a finger rests on it.
    pub(crate) fn pressed_tile(&self) -> Option<&str> {
        match &self.target {
            Some(Target::Tile(key)) if self.fingers.resting().is_some() => Some(key),
            _ => None,
        }
    }

    /// The flag a host of the window reads in the touch itself, to raise the keyboard when a lift will open a text.
    pub(crate) fn keyboard_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.keyboard)
    }

    fn set_keyboard(&self, wanted: bool) {
        self.keyboard.store(wanted, Ordering::Relaxed);
    }

    fn keyboard_wanted(&self) -> bool {
        self.keyboard.load(Ordering::Relaxed)
    }
}
