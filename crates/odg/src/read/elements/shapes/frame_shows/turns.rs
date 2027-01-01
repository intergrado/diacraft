//! How far the direction that a shape's own style gives its words goes.

use std::collections::HashSet;

use super::{FrameShows, automatic_keys, view_from};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::{Cx, Kindof};
use crate::read::styling::props::{self, Out};
use crate::read::values::cells;

/// How far the direction of a shape's words goes, by its element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Turns {
    /// The shape has a block of words: its direction, and its margins and alignments turn with the words.
    Block,
    /// A line, a connector or a frame with no text box: its direction alone.
    Direction,
    /// A dimension line, which passes over the mode, and whatever else has no words of its own.
    Never,
}

impl Turns {
    /// The one of an element of `kind` whose frame shows `shows`.
    pub(super) fn of(kind: Kindof, shows: Option<FrameShows>) -> Turns {
        match kind {
            Kindof::Line | Kindof::Connector => Turns::Direction,
            Kindof::Group | Kindof::Object(_) => Turns::Never,
            Kindof::Frame if !matches!(shows, Some(FrameShows::Text(_))) => Turns::Direction,
            _ => Turns::Block,
        }
    }

    /// Puts in `local` what the automatic graphic style at `graphic` says of the direction of the words, and for words that run down, the margins and alignment of the block.
    pub(super) fn apply(self, r: &mut Reader, cx: &mut Cx<'_>, graphic: Option<usize>, local: &mut Out) -> Result<(), OdgError> {
        let Some(down) = cx.set.mode_of(graphic).filter(|_| self != Turns::Never) else { return Ok(()) };
        // A mode that the graphic properties say is a cell of the shape's either way; the paragraph properties alone say it where the words run down.
        let said_there = graphic.and_then(|at| cx.set.get(at)).is_some_and(|style| style.words.graphic_mode.is_some());
        if down || said_there {
            local.direct.push(("TextDirection", cells::plain(f64::from(u8::from(down)))));
        }
        if self != Turns::Block {
            return Ok(());
        }
        let Some(alignments) = cx.set.down_of(r, graphic) else { return Ok(()) };
        let view = view_from(r, cx, &[graphic])?;
        props::turn(r, &view, alignments, &cx.sheets.blank_margins, &mut local.direct);
        // What the markup says of these cells, for a style with DiaCraft's data: the turned ones, and which of them the shape's own style says.
        let Some(at) = graphic.filter(|at| cx.set.get(*at).is_some_and(|style| !style.dia.tier2.is_empty())) else { return Ok(()) };
        let resolved = cx.res.resolved(r, cx.set, at)?;
        let mut own_keys = HashSet::new();
        automatic_keys(cx.set, &resolved, &mut own_keys);
        // (A margin that DiaCraft gives where a side has none is said by no style.)
        props::turn(r, &view, alignments, &[], &mut local.said.cells);
        let across = cx.set.get(at).is_some_and(|style| style.words.place.is_some());
        props::turn_own(&own_keys, across, &mut local.said.own);
        Ok(())
    }
}
