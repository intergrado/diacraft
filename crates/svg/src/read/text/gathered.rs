//! What the walk of one `text` element gathers.

use super::{Ask, Found, Piece, script, width};
use crate::read::style::Style;

/// How far off its line a run may stand and still be on it, in sizes of the text round it.
const ON_LINE: f64 = 0.1;
/// From how far a move to the right within a piece reads as a space, in sizes of the text round it. A move of half a size or more
/// starts a piece of its own (`Ask::jumps`).
const SPACE_FROM: f64 = 0.15;

/// What the walk of one `text` element gathers.
#[derive(Default)]
pub(super) struct Gathered {
    pub(super) pieces: Vec<Piece>,
    pub(super) pending: Ask,
    /// The last letter was white space, so that more of it collapses.
    pub(super) after_space: bool,
    /// The runs of letters met, shown or not, so that a span can say whether it held any.
    pub(super) runs_met: u64,
    /// The size of the text round the element being read, which a smaller run of it is raised or lowered beside.
    pub(super) around: f64,
    /// How far the letters of the piece being read have moved down from its line, in user units.
    pub(super) fall: f64,
}

impl Gathered {
    /// Adds a run, in a new piece when it was asked away from the line. Says whether it stands off its line and is drawn on it.
    pub(super) fn push(&mut self, text: String, style: &Style) -> bool {
        if text.is_empty() {
            return false;
        }
        let ask = std::mem::take(&mut self.pending);
        let em = self.around.max(style.font_size);
        let moved = self.fall + ask.dy.unwrap_or(0.0);
        let leaves = ask.dy.is_some_and(|d| d != 0.0) && moved.abs() > ON_LINE * em && self.position_of(style, moved) == 0;
        let mut aside = 0.0;
        if self.pieces.is_empty() || ask.jumps(em) || leaves {
            self.begin(ask, style);
        } else {
            self.fall = moved;
            aside = ask.dx.unwrap_or(0.0);
        }
        let below = self.fall - style.raise;
        let pos = script::position(style.font_size, self.around, below);
        let size = if pos == 0 { style.font_size } else { self.around };
        if let Some(piece) = self.pieces.last_mut() {
            piece.fall = self.fall;
            piece.gap += aside;
            let mut run = Found { text, style: style.clone(), pos, size };
            if aside >= SPACE_FROM * em {
                space_before(piece, &mut run);
            }
            piece.runs.push(run);
        }
        pos == 0 && below.abs() > ON_LINE * em
    }

    /// A new piece at what was asked. A move down is where its line is, but for one that raises or lowers its first letters beside a
    /// shift of theirs: the two are one place, off the line.
    fn begin(&mut self, mut ask: Ask, style: &Style) {
        let own = ask.dy.unwrap_or(0.0);
        self.fall = 0.0;
        if style.raise != 0.0 && self.position_of(style, own) != 0 {
            ask.dy = None;
            self.fall = own;
        }
        self.pieces.push(Piece { ask, runs: Vec::new(), gap: 0.0, fall: 0.0 });
    }

    /// The `Pos` of letters of `style` moved down by `fall` from their line.
    fn position_of(&self, style: &Style, fall: f64) -> u8 {
        script::position(style.font_size, self.around, fall - style.raise)
    }
}

/// Puts the space a reader takes the move before `next` for into the text, unless one stands there: at the end of the letters before,
/// or at the start of `next` when those are raised or lowered and it is not. The move is in the piece's `gap`, so the width of the
/// space is taken off it.
fn space_before(piece: &mut Piece, next: &mut Found) {
    let Some(last) = piece.runs.last_mut() else { return };
    if last.text.ends_with(char::is_whitespace) || next.text.starts_with(char::is_whitespace) {
        return;
    }
    let holder = if last.pos != 0 && next.pos == 0 {
        next.text.insert(0, ' ');
        &next.style
    } else {
        last.text.push(' ');
        &last.style
    };
    piece.gap -= width(" ", holder.font_size, holder.weight >= 600, holder.family.as_deref());
}
