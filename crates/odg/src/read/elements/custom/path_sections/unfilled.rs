//! The path of a custom shape with `F` in the sets that have no fill now.

use super::{Tok, tokens};

/// One set of subpaths: the words of the path up to its `N`.
#[derive(Default)]
struct Set<'p> {
    words: Vec<Tok<'p>>,
    /// Whether it draws anything: a word that is a number or a name.
    draws: bool,
    /// It says `F`, no fill.
    unfilled: bool,
    /// It says `S`, no line.
    unstroked: bool,
}

impl Set<'_> {
    fn write(&self, out: &mut String) {
        for word in &self.words {
            if !out.is_empty() {
                out.push(' ');
            }
            match word {
                Tok::Cmd(command) => out.push(*command),
                Tok::Param(text) => out.push_str(text),
            }
        }
    }
}

/// The `draw:enhanced-path` `path` with `F` in each set whose section has no fill and that does not say so, and which of the sections those are. `no_fill` says it of each section that the path makes, in order.
/// `None` when no set lacks the letter, or when it cannot be told which set makes which section: the sets that draw are as many as the sections, or every section has no fill and no set says so. A set with no
/// line says another thing with the letter, that it is not shown.
pub(crate) fn unfilled(path: &str, no_fill: &[bool]) -> Option<(String, Vec<bool>)> {
    let mut sets = sets_of(path);
    let drawing = sets.iter().filter(|set| set.draws).count();
    let one_each = drawing == no_fill.len();
    let all = no_fill.iter().all(|no_fill| *no_fill) && !sets.iter().any(|set| set.unfilled);
    if !one_each && !all {
        return None;
    }
    let mut any = false;
    let mut given = vec![!one_each; no_fill.len()];
    for (at, set) in sets.iter_mut().filter(|set| set.draws).enumerate() {
        let lacks = !set.unfilled && (!one_each || no_fill.get(at) == Some(&true));
        if !lacks {
            continue;
        }
        if set.unstroked {
            return None;
        }
        let end = set.words.len().saturating_sub(usize::from(matches!(set.words.last(), Some(Tok::Cmd('N')))));
        set.words.insert(end, Tok::Cmd('F'));
        any = true;
        if let Some(given) = given.get_mut(at).filter(|_| one_each) {
            *given = true;
        }
    }
    if !any {
        return None;
    }
    let mut out = String::with_capacity(path.len());
    for set in &sets {
        set.write(&mut out);
    }
    Some((out, given))
}

/// The sets of `path`, each with the `N` that ends it.
fn sets_of(path: &str) -> Vec<Set<'_>> {
    let mut sets = vec![Set::default()];
    for word in tokens(path) {
        let Some(set) = sets.last_mut() else { break };
        let ends = matches!(word, Tok::Cmd('N'));
        match word {
            Tok::Cmd('F') => set.unfilled = true,
            Tok::Cmd('S') => set.unstroked = true,
            Tok::Param(_) => set.draws = true,
            Tok::Cmd(_) => {}
        }
        set.words.push(word);
        if ends {
            sets.push(Set::default());
        }
    }
    sets
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/custom/path_sections/unfilled/tests.rs"]
mod tests;
