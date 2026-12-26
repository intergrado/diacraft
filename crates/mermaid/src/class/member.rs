//! How a member of a class is written and how it shows: its parts, and the angle brackets of its generic types.
//!
//! The text is passed over a fixed number of times, and no pattern goes back.

use super::Member;

/// The visibility a member may start with.
const VISIBILITIES: [char; 4] = ['+', '-', '#', '~'];

/// A member, and whether it is a method. `None` for a method with no name before its `(`.
pub(crate) fn split(written: &str) -> Option<(Member, bool)> {
    let text = written.trim();
    let visibility = text.chars().next().filter(|first| VISIBILITIES.contains(first));
    let rest = text.get(visibility.map_or(0, char::len_utf8)..).unwrap_or_default();
    // A method has a `)` after its first character, and a `(` before the last one.
    let is_method = text.char_indices().any(|(at, c)| at > 0 && c == ')');
    let ends = is_method.then(|| brackets(rest)).flatten();
    match ends {
        Some((open, close)) => method(visibility, rest, open, close).map(|member| (member, true)),
        None => Some((attribute(visibility, rest), false)),
    }
}

/// `text` with each pair of tildes in it as angle brackets: the tildes of a piece between commas are paired from the outside in, and two pieces with one tilde each are one piece. A tilde with
/// no partner stays. The answer has as many characters as `text`.
pub(crate) fn paired(text: &str) -> String {
    let pieces: Vec<&str> = text.split(',').collect();
    let tildes: Vec<usize> = pieces.iter().map(|piece| piece.matches('~').count()).collect();
    let mut shown = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(piece) = pieces.get(at) {
        let mut end = at;
        if tildes.get(at) == Some(&1) {
            // The next piece with any tilde closes this one when it has just one.
            let later = tildes.iter().enumerate().skip(at.saturating_add(1)).find(|(_, count)| **count > 0);
            if let Some((other, 1)) = later {
                end = other;
            }
        }
        if at > 0 {
            shown.push(',');
        }
        if end == at {
            pair_into(piece, &mut shown);
        } else {
            pair_into(&pieces.get(at..=end).unwrap_or_default().join(","), &mut shown);
        }
        at = end.saturating_add(1);
    }
    shown
}

/// Adds `piece` to `shown`, its first tilde with its last, its second with the one before that and so on.
fn pair_into(piece: &str, shown: &mut String) {
    let count = piece.matches('~').count();
    let mut seen = 0_usize;
    for c in piece.chars() {
        if c != '~' {
            shown.push(c);
            continue;
        }
        let from_end = count.saturating_sub(seen).saturating_sub(1);
        shown.push(match seen.cmp(&from_end) {
            std::cmp::Ordering::Less => '<',
            std::cmp::Ordering::Greater => '>',
            std::cmp::Ordering::Equal => '~',
        });
        seen = seen.saturating_add(1);
    }
}

/// The last `)` of `rest` and the last `(` before it.
fn brackets(rest: &str) -> Option<(usize, usize)> {
    let close = rest.rfind(')')?;
    let open = rest.get(..close)?.rfind('(')?;
    Some((open, close))
}

/// The method of `rest`, whose parameters stand between the brackets at `open` and `close`. `None` when nothing is named before them.
fn method(visibility: Option<char>, rest: &str, open: usize, close: usize) -> Option<Member> {
    let name = rest.get(..open).unwrap_or_default().trim();
    if name.is_empty() {
        return None;
    }
    let parameters = rest.get(open.saturating_add(1)..close).unwrap_or_default().trim();
    let after = rest.get(close.saturating_add(1)..).unwrap_or_default().trim_end();
    // The classifier is the last character, or else the one right after the `)`.
    let (classifier, returned) = match classified(after) {
        (None, _) => match after.chars().next().filter(|c| matches!(c, '$' | '*')) {
            Some(first) => (Some(first), after.get(first.len_utf8()..).unwrap_or_default()),
            None => (None, after),
        },
        found => found,
    };
    let returned = returned.trim();
    let returned = returned.strip_prefix(':').unwrap_or(returned).trim_start();
    let mut text = visibility.map(String::from).unwrap_or_default();
    text.push_str(&paired(name));
    text.push('(');
    text.push_str(&paired(parameters));
    text.push(')');
    if !returned.is_empty() {
        text.push_str(" : ");
        text.push_str(&paired(returned));
    }
    Some(member(text, classifier))
}

fn attribute(visibility: Option<char>, rest: &str) -> Member {
    let (classifier, rest) = classified(rest);
    let mut text = visibility.map(String::from).unwrap_or_default();
    text.push_str(&paired(rest.trim()));
    member(text, classifier)
}

/// The classifier that `text` ends with, and `text` without it.
fn classified(text: &str) -> (Option<char>, &str) {
    let text = text.trim_end();
    match text.chars().next_back().filter(|c| matches!(c, '$' | '*')) {
        Some(last) => (Some(last), text.get(..text.len().saturating_sub(last.len_utf8())).unwrap_or_default().trim_end()),
        None => (None, text),
    }
}

fn member(text: String, classifier: Option<char>) -> Member {
    Member { text, is_static: classifier == Some('$'), is_abstract: classifier == Some('*') }
}
