//! Where the lines of a text stand in its block, reckoned with the widths of common letters and no font.

use super::words::MAX_COUNTED;

/// How far apart the places stand along a line, as a share of the letters' size, and in how many rows over the height of a capital.
const APART: f64 = 0.08;
const ROWS: usize = 9;

/// The most places of one text, however long: a longer one has them farther apart, over all of its lines.
const MAX_PLACES: usize = 256;

/// A line's height, and where a capital stands in it from its top and its bottom, as shares of the letters' size.
const LINE: f64 = 1.2;
const ABOVE: f64 = 0.18;
const BELOW: f64 = 0.3;

/// How much wider than the block a line, and a word that is cut, may be reckoned and still be taken to fit: the width of the letters is a guess.
const LINE_FITS: f64 = 1.03;
const WORD_FITS: f64 = 1.1;

/// Where the lines of a text stand in its block, in the frame of a block whose words run across: `u` along a line and `v` up.
pub(super) struct Lines {
    pub(super) widths: Vec<f64>,
    /// The left end and the right end of the room of a line.
    pub(super) room: (f64, f64),
    /// How much of the room that a line leaves lies before it: 0 for left, 1 for right.
    pub(super) before: f64,
    /// The top of the first line.
    pub(super) head: f64,
    pub(super) size: f64,
}

impl Lines {
    /// The widths of the lines that `text` takes in letters of the size `size` where a line has `room`, 0 for no bound: the words are set one after another, and one that is wider than a line is cut.
    /// A text with no letter is as wide as the first one typed.
    pub(super) fn widths(text: &str, size: f64, room: f64) -> Vec<f64> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut line: Option<f64> = None;
            for word in paragraph.split(' ') {
                let mut wide = word.chars().map(width_of).sum::<f64>() * size;
                if let Some(so_far) = line {
                    let with_it = so_far + width_of(' ') * size + wide;
                    if room <= 0.0 || with_it <= room * LINE_FITS {
                        line = Some(with_it);
                        continue;
                    }
                    lines.push(so_far);
                }
                while room > 0.0 && wide > room * WORD_FITS && lines.len() < MAX_COUNTED {
                    lines.push(room);
                    wide -= room;
                }
                line = Some(wide);
            }
            lines.extend(line);
        }
        if lines.iter().all(|wide| *wide <= 0.0) { vec![width_of('x') * size] } else { lines }
    }

    /// The height of `count` lines of letters of the size `size`.
    pub(super) fn height(count: usize, size: f64) -> f64 {
        count as f64 * LINE * size
    }

    /// The places over the letters, evenly along all the lines set end to end, so that each counts for as much of the text.
    pub(super) fn places(&self) -> Vec<(f64, f64)> {
        let total: f64 = self.widths.iter().sum();
        let columns = (MAX_PLACES / ROWS) as f64;
        let apart = (self.size * APART).max(total / columns);
        if !(total.is_finite() && total > 0.0 && apart > 0.0) {
            return Vec::new();
        }
        let mut places = Vec::with_capacity(MAX_PLACES);
        let (mut along, mut passed) = (apart / 2.0, 0.0);
        for (n, wide) in self.widths.iter().enumerate() {
            let left = self.room.0 + (self.room.1 - self.room.0 - wide) * self.before;
            let top = self.head - self.size * (n as f64 * LINE + ABOVE);
            while along < passed + wide && places.len() < MAX_PLACES {
                for row in 0..ROWS {
                    places.push((left + along - passed, top - self.size * (LINE - ABOVE - BELOW) * (row as f64 + 0.5) / ROWS as f64));
                }
                along += apart;
            }
            passed += wide;
        }
        places
    }
}

/// The width of a letter as a share of its size, as the common sans faces have it: narrow letters, wide ones, capitals, the full width of East Asian ones, and the rest.
fn width_of(letter: char) -> f64 {
    match letter {
        'i' | 'l' | 'j' | 't' | 'f' | 'I' | ' ' | '\'' | '.' | ',' | ';' | ':' | '!' | '|' | '(' | ')' | '[' | ']' => 0.28,
        'r' => 0.34,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.88,
        '\u{2E80}'.. => 1.0,
        letter if letter.is_uppercase() => 0.68,
        _ => 0.55,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/lettering/text/group_words/lines/tests.rs"]
mod tests;
