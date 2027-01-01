//! The margins and the alignment of the words of a shape that runs them down: the paddings turn a quarter clockwise, and the two alignments read as [`Down`] says.

use std::collections::HashSet;

use diacraft_doc::Cell;

use super::{Kind, P, View, padding};
use crate::read::Reader;
use crate::read::styling::words::Down;
use crate::read::values::cells;

/// Each margin cell of words that run down: the padding that is at its side once the words are turned, and the one that is there for words that run across.
pub(crate) const TURNS: [(&str, P, P); 4] = [
    ("TopMargin", P::PaddingLeft, P::PaddingTop),
    ("BottomMargin", P::PaddingRight, P::PaddingBottom),
    ("LeftMargin", P::PaddingBottom, P::PaddingLeft),
    ("RightMargin", P::PaddingTop, P::PaddingRight),
];

/// Puts in `made` the margins and `VerticalAlign` of words that run down, in place of those of words that run across. The shape holds each margin that its chain says as a cell of its own, since
/// the style sheets hold level ones. A margin whose side says no padding once turned, where the side that it has level says one, is DiaCraft's own (`blank`), which the sheet's margin would hide.
pub(crate) fn turn(r: &mut Reader, view: &View<'_>, down: Down, blank: &[(&'static str, Cell)], made: &mut Vec<(&'static str, Cell)>) {
    made.retain(|(name, _)| *name != "VerticalAlign" && TURNS.iter().all(|(turned, ..)| turned != name));
    for (name, turned, level) in TURNS {
        if let Some(cell) = padding(r, view, turned) {
            made.push((name, cell));
        } else if padding(r, view, level).is_some()
            && let Some((_, cell)) = blank.iter().find(|(held, _)| *held == name)
        {
            made.push((name, cell.clone()));
        }
    }
    made.push(("VerticalAlign", cells::plain(f64::from(down.columns))));
}

/// Puts in `own`, the names of the cells that the shape's own style says, those of words that run down, `keys` being what that style states: a margin by the
/// padding that its side reads once turned, or `fo:padding`, and `VerticalAlign` by the alignment across, which `across` says that style states.
pub(crate) fn turn_own(keys: &HashSet<(Kind, P)>, across: bool, own: &mut Vec<&'static str>) {
    let states = |p: P| keys.contains(&(Kind::Graphic, p));
    own.retain(|name| *name != "VerticalAlign" && TURNS.iter().all(|(turned, ..)| turned != name));
    own.extend(TURNS.iter().filter(|(_, turned, _)| states(*turned) || states(P::Padding)).map(|(name, ..)| *name));
    if across {
        own.push("VerticalAlign");
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/styling/props/turned/tests.rs"]
mod tests;
