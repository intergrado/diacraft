//! The change of one attribute's value from the lengths on paper to those of the drawing, or back: each number that is a length is multiplied, and every other character of the value stays.

use super::decimal::{Decimal, shown};
use super::scale::{Scale, Way};

/// The units of a length.
const UNITS: [&str; 6] = ["cm", "mm", "in", "pt", "pc", "px"];

/// The variables of a formula of a custom shape that are lengths: the size of the shape in hundredths of a millimetre.
const SIZES: [&str; 2] = ["logwidth", "logheight"];

/// Of the seven numbers of an arc of a path, the ones that are no length: its turn and its two flags.
const ARC: (usize, [usize; 3]) = (7, [2, 3, 4]);

/// How the values of a file are changed. A function gives `None` for a value that stays as it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Change {
    pub(super) scale: Scale,
    pub(super) way: Way,
}

impl Change {
    /// A plain number that is a length.
    fn number(self, text: &str) -> Option<String> {
        let read = Decimal::read(text).filter(|number| !number.is_zero())?;
        let Scale { paper, drawing } = self.scale;
        match self.way {
            Way::ToDrawing => read.times(drawing, paper).map(shown),
            // What is written on paper is judged by the number a read makes of it.
            Way::ToPaper => Decimal::that_makes(text.parse::<f64>().ok().filter(|n| n.is_finite())?, drawing, paper).map(Decimal::text),
        }
    }

    /// A number with a unit.
    pub(super) fn length(self, text: &str) -> Option<String> {
        let (number, unit) = UNITS.into_iter().find_map(|unit| Some((text.strip_suffix(unit)?, unit)))?;
        Some(format!("{}{unit}", self.number(number)?))
    }

    /// Lengths, each with its unit, between blanks, commas and brackets.
    pub(super) fn lengths(self, text: &str) -> Option<String> {
        words(text, |_, word| self.length(word))
    }

    /// The numbers of a view box.
    pub(super) fn numbers(self, text: &str) -> Option<String> {
        words(text, |_, word| self.number(word))
    }

    /// The places of a transform: what `translate` moves by, and the last two numbers of a `matrix`. One with no unit is a length too.
    pub(super) fn transform(self, text: &str) -> Option<String> {
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        for part in text.split_inclusive(')') {
            let (name, places) = part.split_once('(').unwrap_or((part, ""));
            let from = match name.trim() {
                "translate" => 0,
                "matrix" => 4,
                _ => usize::MAX,
            };
            let made = words(places, |at, word| if at < from { None } else { self.length(word).or_else(|| self.number(word)) });
            changed |= made.is_some();
            match made {
                Some(places) => out.extend([name, "(", &places]),
                None => out.push_str(part),
            }
        }
        changed.then_some(out)
    }

    /// The numbers of a path that has no view box of its own: a connector's, in hundredths of a millimetre of the page.
    pub(super) fn path(self, text: &str) -> Option<String> {
        let mut out = String::with_capacity(text.len());
        let (mut changed, mut arc, mut at) = (false, false, 0usize);
        let mut rest = text;
        while let Some(first) = rest.chars().next() {
            let length = number_length(rest);
            let (token, after) = rest.split_at(length.max(first.len_utf8()));
            rest = after;
            if length == 0 {
                if first.is_ascii_alphabetic() {
                    (arc, at) = (first.eq_ignore_ascii_case(&'a'), 0);
                }
                out.push_str(token);
                continue;
            }
            let stays = arc && at.checked_rem(ARC.0).is_some_and(|place| ARC.1.contains(&place));
            at = at.saturating_add(1);
            let made = if stays { None } else { self.number(token) };
            changed |= made.is_some();
            let written = made.as_deref().unwrap_or(token);
            // Two numbers that only a sign or a point kept apart.
            if out.ends_with(|c: char| c.is_ascii_digit() || c == '.') && !written.starts_with(['-', '+']) {
                out.push(' ');
            }
            out.push_str(written);
        }
        changed.then_some(out)
    }

    /// A formula of a custom shape: the size it names is the one on paper, whichever the file is in.
    pub(super) fn formula(self, text: &str) -> Option<String> {
        self.formula_beside(text, (false, false))
    }

    /// [`Change::formula`] of a shape whose view box has sides that are the frame's (`width`, `height`): along those the size is the box's own number, which is on paper whatever the lengths of the
    /// frame are, so its name stays as it is.
    pub(super) fn formula_beside(self, text: &str, (width, height): (bool, bool)) -> Option<String> {
        let Scale { paper, drawing } = self.scale;
        let mut out = text.to_owned();
        for (size, _) in SIZES.into_iter().zip([width, height]).filter(|(_, is_the_boxes)| !is_the_boxes) {
            let on_paper = format!("({size}*{paper}/{drawing})");
            out = match self.way {
                Way::ToDrawing => each_name(&out, size, &on_paper),
                // A size that a read of the file on paper made is the name alone again, and one the drawing's own is the larger.
                Way::ToPaper => {
                    let larger = format!("({size}*{drawing}/{paper})");
                    out.split(&on_paper).map(|own| each_name(own, size, &larger)).collect::<Vec<_>>().join(size)
                }
            };
        }
        (out != text).then_some(out)
    }
}

/// `text` with each word between blanks, commas and brackets as `change` makes it, given its number and itself. `None` when it changes none.
fn words(text: &str, mut change: impl FnMut(usize, &str) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let (mut changed, mut at) = (false, 0usize);
    for piece in text.split_inclusive(is_between) {
        let word = piece.trim_end_matches(is_between);
        if word.is_empty() {
            out.push_str(piece);
            continue;
        }
        let made = change(at, word);
        at = at.saturating_add(1);
        changed |= made.is_some();
        out.push_str(made.as_deref().unwrap_or(word));
        out.push_str(piece.get(word.len()..).unwrap_or_default());
    }
    changed.then_some(out)
}

fn is_between(c: char) -> bool {
    c.is_ascii_whitespace() || matches!(c, ',' | '(' | ')')
}

/// How many bytes at the start of `text` are a number of a path, 0 for none.
fn number_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let digits = |from: usize| bytes.iter().skip(from).take_while(|b| b.is_ascii_digit()).count();
    let sign = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let whole = digits(sign);
    let mut end = sign.saturating_add(whole);
    let mut any = whole > 0;
    if bytes.get(end) == Some(&b'.') {
        let fraction = digits(end.saturating_add(1));
        any |= fraction > 0;
        end = end.saturating_add(1).saturating_add(fraction);
    }
    if !any {
        return 0;
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end.saturating_add(1)), Some(b'-' | b'+')));
        let power = digits(end.saturating_add(1).saturating_add(sign));
        if power > 0 {
            end = end.saturating_add(1).saturating_add(sign).saturating_add(power);
        }
    }
    end
}

/// `text` with `put` in place of each `name` that is no part of a longer one, nor the name of an equation (`?name`), which is the file's own whatever it is named.
fn each_name(text: &str, name: &str, put: &str) -> String {
    let of_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(name) {
        out.push_str(before);
        let alone = !out.ends_with(of_name) && !out.ends_with('?') && !after.starts_with(of_name);
        out.push_str(if alone { put } else { name });
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/change/tests.rs"]
mod tests;
