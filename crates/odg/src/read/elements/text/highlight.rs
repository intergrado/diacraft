//! The highlight behind the letters of a shape's words (`fo:background-color` of their text properties). A DiaCraft shape has one colour behind its whole text (`TextBkgnd`) and none behind a run,
//! so it takes the highlight that every word of it has, and no other.

use std::rc::Rc;

use crate::ext::hidden_runs;
use crate::read::Reader;
use crate::read::styling::props::{Serves, View};
use crate::read::styling::styles::{Kind, P, Resolved, StyleSet};

/// What the words read so far have behind them.
#[derive(Default)]
pub(crate) enum Highlight {
    /// No word is read yet.
    #[default]
    Unseen,
    /// Every word read has this colour behind it (`None`: nothing).
    Every(Option<String>),
    /// Two words have different things behind them.
    Mixed,
}

impl Highlight {
    /// Notes a word on the row `ix` whose properties are read through `layers`. Hidden words are no words.
    pub(super) fn word(&mut self, r: &mut Reader, set: &StyleSet, layers: &[(Rc<Resolved>, Serves)], ix: u32) {
        if matches!(self, Highlight::Mixed) || hidden_runs::is_hidden(ix) {
            return;
        }
        let behind = View { set, layers: layers.to_vec() }.colour(r, Kind::Text, P::TextBackground);
        match self {
            Highlight::Unseen => *self = Highlight::Every(behind),
            Highlight::Every(one) if *one != behind => *self = Highlight::Mixed,
            _ => {}
        }
    }

    /// The colour every word has behind it, if there is one.
    pub(super) fn of_every_word(self) -> Option<String> {
        match self {
            Highlight::Every(colour) => colour,
            _ => None,
        }
    }
}
