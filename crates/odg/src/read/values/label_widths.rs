//! A list label placed by widths (`text:space-before`, `text:min-label-width`, `text:min-label-distance`), as LibreOffice Draw places the bullet and the words of a line.
//! The reader makes a row's cells from it and the writer makes the widths and the paragraph's indent from the cells, so the two are the two halves of one piece of arithmetic. Lengths are inches.

/// The marks of `Bullet` 1 to 7 as a list says them in the face [`SYMBOL_FACE`], which is LibreOffice's own.
pub(crate) const SYMBOL_MARKS: [char; 7] = ['\u{25CF}', '\u{25CB}', '\u{25AA}', '\u{2751}', '\u{2756}', '\u{27A2}', '\u{2713}'];

/// That face, and the character set it is said with.
pub(crate) const SYMBOL_FACE: &str = "OpenSymbol";
pub(crate) const SYMBOL_CHARSET: &str = "x-symbol";

/// The marks of `Bullet` 1 to 7 in any other face, which a list that names a face of a person's still says them with, and which older files of DiaCraft say in no face.
pub(crate) const MARKS: [char; 7] = ['\u{2022}', '\u{25C6}', '\u{25AA}', '\u{25A1}', '\u{2756}', '\u{27A2}', '\u{2713}'];

/// The distance between the default tab stops where nothing states one.
pub(crate) const DEFAULT_TAB: f64 = 0.5;

/// The gap that a cell states where the words start at the bullet's own place: 0.001 cm, since 0 stands for the next stop.
pub(crate) const LEAST_GAP: f64 = 0.001 / 2.54;

/// How far two lengths may be apart and say the same: less than a hundredth of a millimetre, the grid LibreOffice places on.
const SAME: f64 = 0.000_3;

/// The smallest and the largest share of the letters that LibreOffice draws a bullet at.
pub(crate) const SHARES: (f64, f64) = (0.25, 4.0);

/// The share that LibreOffice draws where a level states no size.
pub(crate) const NO_SIZE: f64 = 0.45;

/// The size of the letters where the row of the first character states none: 12 points.
pub(crate) const LETTERS: f64 = 12.0 / 72.0;

/// The widths of a level: the space before its label, the least width of the label and the least distance from it to the words.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Widths {
    pub space: f64,
    pub width: f64,
    pub distance: f64,
}

/// The cells of a line that say where its bullet and its words are: `IndLeft`, `IndFirst` and the gap (`TextPosAfterBullet` as it stands, above 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lines {
    pub left: f64,
    pub first: f64,
    pub gap: f64,
}

/// What a level's `text:list-level-position-and-space-mode` says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Unsaid,
    Widths,
    Alignment,
}

impl Widths {
    /// The lines of a paragraph whose `fo:margin-left` is `margin` and `fo:text-indent` is `indent` under these widths. The words of the first line start at `margin + space + width + indent` or at the
    /// bullet's end when that is further right, and the bullet at `max(width, -indent) + distance` before them, not before the left edge.
    pub(crate) fn lines(self, margin: f64, indent: f64) -> Lines {
        let left = margin + self.space + self.width;
        let first = left + indent;
        let start = (first - self.width.max(-indent) - self.distance).max(0.0);
        let gap = first - start;
        Lines { left, first: start - left, gap: if gap > 1e-9 { gap } else { LEAST_GAP } }
    }

    /// The widths that a new level has for `lines`: the label as wide as the gap, or as the hang of the first line, and the space before it what `IndLeft` leaves, which may be less than 0.
    pub(crate) fn for_lines(lines: Lines) -> Widths {
        let width = lines.gap.max(-(lines.first + lines.gap));
        Widths { space: lines.left - width, width, distance: 0.0 }
    }

    /// The paragraph's `fo:margin-left` and `fo:text-indent` that say `lines` under these widths, or as near as these widths come to them ([`Widths::serves`]).
    pub(crate) fn paragraph(self, lines: Lines) -> (f64, f64) {
        (snapped(lines.left - self.space - self.width), snapped(lines.first + lines.gap))
    }

    /// Whether a paragraph under these widths reads back as `lines`: the level gives the gap the line asks for.
    pub(crate) fn serves(self, lines: Lines) -> bool {
        let (margin, indent) = self.paragraph(lines);
        let read = self.lines(margin, indent);
        near(read.left, lines.left) && near(read.first, lines.first) && near(read.gap, lines.gap)
    }
}

/// Whether a list of the symbol face that says `size` (a row's `BulletFontSize`) has to say that its mark is a number: one that does not is taken for another program's.
pub(crate) fn says_a_size_of_its_own(size: Option<f64>) -> bool {
    size_text(size) != size_text(None)
}

/// The mark that an older file says where a list of the symbol face says `mark`.
pub(crate) fn mark_before(mark: &str) -> Option<char> {
    let mut chars = mark.chars();
    let mark = chars.next().filter(|_| chars.next().is_none())?;
    SYMBOL_MARKS.iter().position(|symbol| *symbol == mark).and_then(|at| MARKS.get(at).copied())
}

/// The widths that the level of a new list of a row is written with: each new list says its label by widths, for LibreOffice takes no indent from a label alignment.
pub(crate) fn widths_of_new(left: Option<f64>, first: Option<f64>, gap: Option<f64>) -> Widths {
    Widths::for_lines(lines_of(left, first, gap))
}

/// The `fo:font-size` of a new or changed level for the `BulletFontSize` of a row: the share of the letters that it says, as a percentage, the nearer limit for a share that LibreOffice does not draw,
/// and 100 % for none (the cell's 0 and -1), since a level that states no size is drawn at 45 %. A size in inches, above 0, is its share of letters of [`LETTERS`].
pub(crate) fn size_text(size: Option<f64>) -> String {
    let share = match size {
        Some(size) if size < 0.0 => -size,
        Some(size) if size > 0.0 => size / LETTERS,
        _ => 1.0,
    };
    percent_text(share.clamp(SHARES.0, SHARES.1))
}

/// The gap that a `TextPosAfterBullet` of 0 or less comes to for a row with the indents `left` and `first` where the tab distance is `tab`: to the next stop right of the bullet's start. The bullet's
/// width is no part of the widths that a file states, which has no faces.
pub(crate) fn gap_of_the_stops(left: f64, first: f64, tab: f64) -> f64 {
    diacraft_text::bullet_gap(left + first, 0.0, 0.0, left, tab)
}

/// The lines that the cells of a row say: an `IndLeft` and an `IndFirst` it holds (0 else) and its `TextPosAfterBullet`, which at 0 or less is the gap of the stops at the tab distance where
/// nothing states one. A row whose shape states another has its gap said before ([`crate::write::paragraphs::stop_gap`]).
pub(crate) fn lines_of(left: Option<f64>, first: Option<f64>, gap: Option<f64>) -> Lines {
    let (left, first) = (left.unwrap_or(0.0), first.unwrap_or(0.0));
    Lines { left, first, gap: gap.filter(|gap| *gap > 0.0).unwrap_or_else(|| gap_of_the_stops(left, first, DEFAULT_TAB)) }
}

/// The mode that the attribute's `value` names, [`Mode::Unsaid`] for none and for a word that is neither.
pub(crate) fn mode_of(value: Option<&str>) -> Mode {
    match value.map(str::trim) {
        Some("label-alignment") => Mode::Alignment,
        Some("label-width-and-position") => Mode::Widths,
        _ => Mode::Unsaid,
    }
}

/// The `fo:font-size` that says a share of the letters' size (`0.45` is `45%`).
pub(crate) fn percent_text(share: f64) -> String {
    format!("{}%", (share * 100.0 * 1e9).round() / 1e9)
}

/// The share of the letters' size that a level's `fo:font-size` of `percent` % gives a bullet, held as LibreOffice draws it: less than 25 % at 25 %, more than 400 % at 100 %. `None` for 100 %, which
/// needs no cell.
pub(crate) fn drawn_share(percent: f64) -> Option<f64> {
    let share = percent / 100.0;
    let held = if share < SHARES.0 {
        SHARES.0
    } else if share > SHARES.1 {
        1.0
    } else {
        share
    };
    ((held - 1.0).abs() > 1e-9).then_some(held)
}

/// Whether a level places its label by widths: it states one of the three widths, or its mode is `label-width-and-position`, the default. A level with no mode that holds a label alignment and no width
/// is placed by the alignment, and so is one with no `style:list-level-properties` of a list style of one level (`bare`), as DiaCraft wrote a list without indents.
pub(crate) fn by_widths(mode: Mode, widths: bool, aligned: bool, bare: bool) -> bool {
    widths
        || match mode {
            Mode::Alignment => false,
            Mode::Widths => true,
            Mode::Unsaid => !aligned && !bare,
        }
}

/// `inches` with the dust of a subtraction taken off, so that no length is written as `-0cm`.
fn snapped(inches: f64) -> f64 {
    if inches.abs() < 1e-9 { 0.0 } else { inches }
}

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < SAME
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/values/label_widths/tests.rs"]
mod tests;
