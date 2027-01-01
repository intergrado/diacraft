use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;

use super::*;

const NO_TEXT: TextSource<'static> = TextSource { text: "", byte_at: &[0] };

/// A face with these characters, `gid` 1 and up in their order.
fn face(chars: &str) -> Face {
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(SynthFont::new("Parts").chars(chars, 500).build()).added, 1);
    db.resolve("Parts", diacraft_fonts::FontStyle::default()).face
}

/// The glyphs of `letters`, one each, the character `n` at `n` inches.
fn one_each(letters: &str) -> Vec<PlacedGlyph> {
    let glyph = |(n, c)| PlacedGlyph { gid: 1, x: n as f64, y: 0.0, advance: 1.0, chars: n..n + 1, drawn: Drawn::Letter(c), rtl: false };
    letters.chars().enumerate().map(glyph).collect()
}

fn run<'a>(face: &'a Face, glyphs: &'a [PlacedGlyph], source: TextSource<'a>) -> TextRun<'a> {
    TextRun {
        face,
        size: 1.0,
        x_scale: 1.0,
        embolden: 0.0,
        slant: 0.0,
        color: Rgba::BLACK,
        by_hand: false,
        glyphs,
        source,
        to_paper: Affine::IDENTITY,
    }
}

#[test]
fn a_run_parts_at_the_letters_a_target_cannot_write() {
    let face = face("a");
    let parted = |letters: &str| {
        let glyphs = one_each(letters);
        run(&face, &glyphs, NO_TEXT).stretches(|cluster| cluster.letters().all(|c| c != 'X'), |_, _| true)
    };
    let parts = |list: &[(usize, usize)]| list.iter().map(|(from, to)| *from..*to).collect::<Vec<_>>();
    assert_eq!(parted("ab cd"), parts(&[(0, 5)]));
    assert_eq!(parted("ab X cd"), parts(&[(0, 3), (4, 7)]));
    assert_eq!(parted("Xab"), parts(&[(1, 3)]));
    assert_eq!(parted("XX"), parts(&[]));
    // A space alone between two such letters is no words: it goes with the outlines. A run of spaces is a run as any other.
    assert_eq!(parted("ab X X cd"), parts(&[(0, 3), (6, 9)]));
    assert_eq!(parted("  "), parts(&[(0, 2)]));
}

#[test]
fn a_stretch_ends_where_the_order_of_the_text_does() {
    let face = face("a");
    let mut glyphs = one_each("abcd");
    glyphs.rotate_left(2);
    let stretches = run(&face, &glyphs, NO_TEXT).stretches(|_| true, |before, cluster| cluster.follows(before));
    assert_eq!(stretches, [0..2, 2..4], "c d a b");
}

#[test]
fn a_letter_built_from_its_parts_names_each_of_them() {
    // One letter of the text, drawn by the glyphs of these characters.
    let built = |letter: &str, drawn_by: &str, rtl: bool| {
        let face = face("G\u{302}\u{323}\u{E2}fi");
        let count = letter.chars().count();
        let mut glyphs: Vec<PlacedGlyph> = drawn_by
            .chars()
            .map(|c| PlacedGlyph { gid: face.glyph_for(c), x: 0.0, y: 0.0, advance: 1.0, chars: 0..count, drawn: Drawn::Rest, rtl })
            .collect();
        glyphs[0].drawn = Drawn::Cluster(letter.into());
        let mut byte_at: Vec<usize> = letter.char_indices().map(|(at, _)| at).collect();
        byte_at.push(letter.len());
        let run = run(&face, &glyphs, TextSource { text: letter, byte_at: &byte_at });
        let cluster = run.clusters().next().unwrap();
        run.built_from(&cluster)
    };
    let parts = |list: &[&str]| Some(list.iter().map(|part| (*part).to_owned()).collect::<Vec<_>>());
    assert_eq!(built("\u{11C}", "G\u{302}", false), parts(&["G", "\u{302}"]));
    assert_eq!(built("G\u{302}", "G\u{302}", false), parts(&["G", "\u{302}"]));
    // A base with a mark of its own, `â`, under which the other mark stands: the mark is known by its glyph.
    assert_eq!(built("\u{1EAD}", "\u{E2}\u{323}", false), parts(&["a\u{302}", "\u{323}"]));
    assert_eq!(built("\u{11C}", "G", false), None, "one glyph");
    assert_eq!(built("fi", "fi", false), None, "no marks");
    assert_eq!(built("\u{11C}", "\u{302}G", true), None, "right to left the mark comes first");
}
