//! The walk over the actions of a metafile, and the group each action's number belongs to.

mod comment;

use crate::model::Detail;

use super::cursor::Cursor;
use super::player::Player;
use super::{clipping, gradient, hatch, images, lines, nested, settings, shapes, text};

/// The number of a comment action.
const COMMENT: u16 = 512;
/// The number of the gradient of a polypolygon, the one action drawn between the two comments of a gradient.
const GRADIENT_OF_POLYGONS: u16 = 148;

impl Player<'_, '_> {
    /// Plays the `count` actions that start at `rest`.
    pub fn play(&mut self, count: u32, mut rest: Cursor) {
        let last_end = comment::last_gradient_end(count, rest);
        let mut in_gradient = false;
        for index in 0..count {
            if !self.cv.budget.alive() {
                return;
            }
            let Some((kind, version, body)) = next_action(&mut rest) else {
                self.cv.note(Detail::CutShort, || "the file ends before its last action does".to_owned());
                return;
            };
            if !self.cv.budget.action() || !self.cv.budget.work(body.left() as u64 / 4 + 1) {
                return;
            }
            if in_gradient {
                match kind {
                    COMMENT => in_gradient = !comment::ends_gradient(body),
                    GRADIENT_OF_POLYGONS => self.act(kind, version, body),
                    _ => {}
                }
            } else if kind == COMMENT {
                // A sequence with no end is drawn as usual.
                in_gradient = comment::begins_gradient(body) && last_end.is_some_and(|end| end > index);
            } else if kind != GRADIENT_OF_POLYGONS {
                self.act(kind, version, body);
            }
        }
    }

    /// Plays one action. One whose fields go past its block, or make no sense, is left out and reported.
    fn act(&mut self, kind: u16, version: u16, mut body: Cursor) {
        let c = &mut body;
        let done = match kind {
            0 => Some(()),
            100 | 101 | 103..=108 | 110 | 111 | 142 => shapes::draw(self, kind, version, c),
            102 | 109 => lines::draw(self, kind, version, c),
            112..=115 | 146 => text::draw(self, kind, version, c),
            116..=124 => images::draw(self, kind, c),
            125 | GRADIENT_OF_POLYGONS => gradient::draw(self, kind, c),
            126 => hatch::draw(self, c),
            127 => {
                self.skip("a wallpaper");
                Some(())
            }
            128..=131 => clipping::draw(self, kind, c),
            132..=141 | 144 | 145 | 149..=151 => settings::apply(self, kind, c),
            143 | 147 => nested::draw(self, kind, c),
            _ => {
                self.cv.note(Detail::RecordSkipped, || format!("an action of the unknown number {kind}"));
                Some(())
            }
        };
        if done.is_none() {
            self.cv.note(Detail::RecordSkipped, || format!("action {kind}, broken"));
        }
    }

    /// Reports an action that is known and not drawn.
    pub fn skip(&mut self, what: &'static str) {
        self.cv.note(Detail::RecordSkipped, || what.to_owned());
    }
}

/// The next action: its number, and the version and bytes of its block. `None` when they are not all there.
pub(super) fn next_action<'a>(rest: &mut Cursor<'a>) -> Option<(u16, u16, Cursor<'a>)> {
    let kind = rest.u16()?;
    let (version, body) = rest.block()?;
    Some((kind, version, body))
}
