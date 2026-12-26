//! How see-through the letters of a run are, `ColorTrans`, as `loext:opacity`: 0 is opaque and writes nothing, and `ColorTrans` 1 - N/100 writes `N%`.
//!
//! **A share goes with a colour** (item 4; items 2, 3 and 5): a colour with no share reads as opaque whatever a level above says, and 0% with no colour is the opaque 0% of
//! automatic letters. So a level given a colour says its share with it, a share is written with a colour, and a run of the automatic colour says so only where a level above gives another.

use std::collections::HashMap;
use std::sync::Arc;

use super::above::Shown;
use super::{Above, Part, Props, View, WORDS_VALUE, automatic, finish, row_parts, text};
use crate::read::values::names::Ns;
use crate::write::splice::attrs::OPACITY;
use crate::write::styling::stylemap::{CellVal, Op, Val, complement_percent};

/// The cell, and the name of its group (see [`super::owned`]).
pub(super) const ID: &str = "ColorTrans";

/// The attribute of letters of a colour that are not to be seen at all, and of opaque ones of the automatic colour, whose `100%` LibreOffice draws white on every ground.
const CLEAR: &str = "0%";

/// The attribute of opaque letters of a colour.
const FULL: &str = "100%";

impl Above {
    /// `props` as a run under this writes it (the module's rules); any other row is given as it is.
    pub(crate) fn say(&self, props: &Arc<Props>) -> Arc<Props> {
        let at = props.parts.iter().position(|p| p.id == ID);
        let held = at.and_then(|at| props.parts.get(at));
        let own = held.and_then(written);
        // The run's own colour is the automatic one, or one that is chosen.
        let marked = automatic::is_automatic(props);
        let chosen = props.parts.iter().find(|p| p.id == automatic::ID && !marked).map(|p| p.sig.clone());
        // A share is written with a colour: where no level says one, with the colour the words are drawn in.
        let added = self.shown.beside_a_share(marked).filter(|_| chosen.is_none() && own.is_some());
        // What tells the colour the run is written with from another: `None` for a run written with none.
        let colour = chosen.or_else(|| added.map(|hex| format!("{hex}|")));
        let coloured = colour.is_some();
        // A run that names no colour under a style that gives one is written with the one it shows.
        let is_automatic = marked || (self.shown == Shown::Automatic && !self.coloured);
        let said = match held {
            // An opaque run says so where something above may say that the letters are see-through.
            Some(_) => own.or_else(|| self.full.then_some(if is_automatic && !coloured { CLEAR } else { FULL })),
            None => self.share.as_deref().filter(|_| coloured),
        };
        // A run of the automatic colour says so under a level that gives another (item 5).
        let says_automatic = marked && !coloured && self.coloured;
        if !coloured && !says_automatic && said == own {
            return Arc::clone(props);
        }
        let mut parts = props.parts.clone();
        if coloured || said != own {
            // A share stands beside its colour, so another colour has it written again: the style the run is made from may hold none, or another one.
            let sig = match &colour {
                Some(colour) => format!("colour:{}:{colour}", said.unwrap_or_default()),
                None => held.map(|held| held.sig.clone()).unwrap_or_default(),
            };
            let mut share = share_part(sig, said);
            // An opaque run with a colour says no share. The removal is said too, so that a share kept from the style the run is made from is not written beside the colour.
            if coloured && said.is_none() {
                share.ops.push(Op { prop: 2, ns: Ns::Other, local: OPACITY, val: Val::Remove });
            }
            put_part(&mut parts, share, None);
        }
        if let (Some(hex), Some(colour)) = (added, colour) {
            put_part(&mut parts, Part { id: automatic::ID, sig: colour, ops: vec![text(2, Ns::Fo, "color", hex)], faces: Vec::new() }, at);
        }
        for part in parts.iter_mut().filter(|p| p.id == automatic::ID) {
            if says_automatic {
                part.ops.push(automatic::said());
            }
            if coloured {
                // A level given a colour says the automatic one no longer (item 2): with `true` left beside it LibreOffice does not show the colour.
                part.ops.push(Op { prop: 2, ns: Ns::Style, local: automatic::ATTRIBUTE, val: Val::Remove });
                // A colour beside 0% is written again with it: without the colour the 0% would be read as automatic letters' opaque one.
                if said == Some(CLEAR) {
                    part.sig.push_str("+clear");
                }
            }
        }
        let mut key = added.map_or_else(|| props.key.clone(), |hex| with_colour(&props.key, hex));
        // What the run says and its row does not tells its style from that of the same row under another style.
        if let Some(said) = said.filter(|_| own.is_none()) {
            key.push('+');
            key.push_str(if said == FULL { "full" } else { said });
        }
        if says_automatic {
            key.push_str("+automatic");
        }
        finish(key, parts, props.bullet, props.list.clone())
    }

    /// [`Above::say`] for every run of `views`, a row that many runs share made once.
    pub(crate) fn say_runs(&self, views: &mut [View]) {
        // Each row made, by the place of the row it was made from, which is kept so that no other takes its place while the walk lasts.
        let mut made: HashMap<*const Props, (Arc<Props>, Arc<Props>)> = HashMap::new();
        for view in views {
            let runs = view.runs.iter_mut().map(|run| &mut run.props);
            for props in runs.chain(std::iter::once(&mut view.typed_on)).flatten() {
                let (_, said) = made.entry(Arc::as_ptr(props)).or_insert_with(|| (Arc::clone(props), self.say(props)));
                *props = Arc::clone(said);
            }
        }
    }
}

/// The group of a run's `ColorTrans`: a share from 0 to 1, and nothing is written for the opaque one.
pub(super) fn part(v: &CellVal) -> Result<Part, &'static str> {
    let percent = complement_percent(v).map_err(|_| WORDS_VALUE)?;
    let said = (v.number != Some(0.0)).then_some(percent.as_str());
    Ok(share_part(row_parts::sig_of(v), said))
}

/// The group of a share that writes `said`.
fn share_part(sig: String, said: Option<&str>) -> Part {
    let ops = said.map(|said| text(2, Ns::Other, OPACITY, said)).into_iter().collect();
    Part { id: ID, sig, ops, faces: Vec::new() }
}

/// The share `part` writes, when it writes one.
fn written(part: &Part) -> Option<&str> {
    part.ops.iter().find_map(|op| match &op.val {
        Val::Text(said) => Some(said.as_str()),
        _ => None,
    })
}

/// Puts `part` in the place of the one of its group, else at `at`, else after the others.
fn put_part(parts: &mut Vec<Part>, part: Part, at: Option<usize>) {
    match parts.iter_mut().find(|held| held.id == part.id) {
        Some(held) => *held = part,
        None => parts.insert(at.unwrap_or(parts.len()).min(parts.len()), part),
    }
}

/// The key of a row that holds the cells of `key` and the colour `hex` for its own, so that it and the row read back with that cell are one (a key names its cells in their order).
fn with_colour(key: &str, hex: &str) -> String {
    const COLOUR: &str = automatic::ID;
    let name = |held: &str| held.split(['=', '~']).next().unwrap_or_default().to_owned();
    let before: usize = key.split_inclusive(';').take_while(|held| name(held).as_str() < COLOUR).map(str::len).sum();
    let (start, rest) = key.split_at_checked(before).unwrap_or((key, ""));
    let own = rest.split_inclusive(';').next().filter(|held| name(held) == COLOUR).map_or(0, str::len);
    format!("{start}{COLOUR}={hex}|;{}", rest.get(own..).unwrap_or_default())
}

/// `props` with what takes back whatever a style may say above it: an opaque `ColorTrans` says that it is, and an automatic `Color` too. Any other row is given as it is.
pub(crate) fn said_in_full(props: &Arc<Props>) -> Arc<Props> {
    Above { full: true, coloured: true, ..Above::default() }.say(props)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/opacity/tests.rs"]
mod tests;
