//! The texts of the made-up masters: words with marks, and the rows that the marks name.

use diacraft_doc::TextPart;
use diacraft_testkit::package::cell;
use proptest::prelude::*;

const CHARS: [&str; 6] = ["a", " ", "\n", "bc", "\t", "\u{2028}"];

/// The two cells that a row of each kind can state.
const CELLS: [(&str, [(&str, &str); 2]); 3] = [
    ("Character", [("Size", "0.3"), ("Style", "1")]),
    ("Paragraph", [("HorzAlign", "0"), ("IndLeft", "0.2")]),
    ("Tabs", [("Position0", "0.5"), ("Alignment0", "0")]),
];

/// A piece of a text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Piece {
    Chars(usize),
    /// The mark of a row, by the place of its kind in [`CELLS`] and its number.
    Mark(usize, u32),
}

/// The text of a shape and its rows of letters, paragraphs and stops: each row states either, both or none of the cells of its kind.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Words {
    pub(super) pieces: Vec<Piece>,
    pub(super) rows: [Vec<Option<[bool; 2]>>; 3],
}

impl Piece {
    fn element(&self) -> String {
        match self {
            Piece::Chars(at) => CHARS[*at].to_owned(),
            Piece::Mark(kind, ix) => format!("<{} IX=\"{ix}\"/>", ["cp", "pp", "tp"][*kind]),
        }
    }
}

impl Words {
    /// The sections of the rows.
    pub(super) fn rows(&self) -> String {
        let mut out = String::new();
        for ((section, cells), rows) in CELLS.iter().zip(&self.rows) {
            let rows: String = rows
                .iter()
                .enumerate()
                .filter_map(|(ix, says)| {
                    let cells: String = cells.iter().zip((*says)?).filter(|(_, says)| *says).map(|((name, value), _)| cell(name, value)).collect();
                    Some(format!("<Row IX=\"{ix}\">{cells}</Row>"))
                })
                .collect();
            if !rows.is_empty() {
                out += &format!("<Section N=\"{section}\">{rows}</Section>");
            }
        }
        out
    }

    pub(super) fn text(&self) -> String {
        if self.pieces.is_empty() { String::new() } else { format!("<Text>{}</Text>", self.pieces.iter().map(Piece::element).collect::<String>()) }
    }
}

/// The parts of the text of a shape in a drawing: characters that follow one another are one part, as a file is read.
pub(super) fn parts(pieces: &[Piece]) -> Vec<TextPart> {
    let of_run = |run: &[Piece]| match run {
        [Piece::Mark(0, ix)] => TextPart::Cp(*ix),
        [Piece::Mark(1, ix)] => TextPart::Pp(*ix),
        [Piece::Mark(_, ix)] => TextPart::Tp(*ix),
        chars => TextPart::Chars(chars.iter().map(Piece::element).collect::<String>().into()),
    };
    pieces.chunk_by(|a, b| matches!((a, b), (Piece::Chars(_), Piece::Chars(_)))).map(of_run).collect()
}

pub(super) fn pieces() -> impl Strategy<Value = Vec<Piece>> {
    let piece =
        prop_oneof![1 => (0..CHARS.len()).prop_map(Piece::Chars), 1 => (0..CELLS.len(), 0..4u32).prop_map(|(kind, ix)| Piece::Mark(kind, ix))];
    prop::collection::vec(piece, 1..7)
}

pub(super) fn words() -> impl Strategy<Value = Words> {
    let rows = || prop::collection::vec(prop::option::weighted(0.8, any::<[bool; 2]>()), 0..4);
    let some = (pieces(), [rows(), rows(), rows()]).prop_map(|(pieces, rows)| Words { pieces, rows });
    prop_oneof![Just(Words { pieces: Vec::new(), rows: [Vec::new(), Vec::new(), Vec::new()] }).boxed(), some.boxed()]
}
