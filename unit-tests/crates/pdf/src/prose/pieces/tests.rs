use super::*;

fn joined(pieces: &[Vec<Span<'_>>]) -> String {
    pieces.iter().flatten().map(|span| span.text).collect()
}

fn lengths(pieces: &[Vec<Span<'_>>]) -> Vec<usize> {
    pieces.iter().map(|piece| piece.iter().map(|span| span.text.chars().count()).sum()).collect()
}

#[test]
fn a_short_text_is_one_piece_with_its_marks_and_what_leads_it() {
    let runs = [Run::plain("Check the "), Run { style: Marks { bold: true, ..Marks::default() }, ..Run::plain("total") }];
    let pieces: Vec<_> = Pieces::new("1.2 ", &runs, 100).collect();
    assert_eq!(pieces.len(), 1);
    assert_eq!(
        pieces[0].iter().map(|span| (span.text, span.marks.bold)).collect::<Vec<_>>(),
        [("1.2 ", false), ("Check the ", false), ("total", true)]
    );
}

#[test]
fn a_text_without_a_character_is_one_piece() {
    assert_eq!(Pieces::new("", &[], 10).count(), 1);
    assert_eq!(Pieces::new("", &[Run::default()], 10).count(), 1);
}

#[test]
fn a_long_text_is_cut_after_a_line_feed_or_a_blank_and_nothing_is_lost() {
    let runs = [Run::plain("one two\nthree four five"), Run::plain(" six")];
    let pieces: Vec<_> = Pieces::new("", &runs, 12).collect();
    assert_eq!(joined(&pieces), "one two\nthree four five six");
    assert_eq!(
        pieces.iter().map(|piece| piece.iter().map(|span| span.text).collect::<String>()).collect::<Vec<_>>(),
        ["one two\n", "three four ", "five six"]
    );
}

#[test]
fn a_word_longer_than_a_piece_is_cut_between_letters() {
    let word = "e\u{301}".repeat(10);
    let runs = [Run::plain(word.as_str())];
    let pieces: Vec<_> = Pieces::new("", &runs, 5).collect();
    assert_eq!(joined(&pieces), word);
    assert_eq!(lengths(&pieces), [4, 4, 4, 4, 4], "no letter is parted from its accent");
    let marks = "\u{301}".repeat(7);
    let runs = [Run::plain(marks.as_str())];
    assert_eq!(lengths(&Pieces::new("", &runs, 5).collect::<Vec<_>>()), [5, 2], "a pile of accents that no piece holds is cut all the same");
}

#[test]
fn runs_without_a_character_count_too() {
    let runs: Vec<Run> = (0..25).map(|_| Run::default()).collect();
    assert_eq!(Pieces::new("", &runs, 10).map(|piece| piece.len()).collect::<Vec<_>>(), [10, 10, 5]);
}
