use super::*;

#[test]
fn a_margin_is_held_to_what_leaves_room_for_text() {
    let kept = |margin: f64| ProseOptions { margin, ..ProseOptions::default() }.kept_margin();
    assert_eq!(kept(0.5), 0.5);
    assert_eq!(kept(0.0), 0.0);
    assert_eq!([kept(-1.0), kept(f64::NAN), kept(f64::INFINITY)], [0.8; 3], "what is no margin is the usual one");
    assert_eq!(kept(5.0), 210.0 / 25.4 / 4.0, "a quarter of the short side is the most");
}

#[test]
fn no_choice_passes_the_most_of_any_report() {
    let asked = ProseOptions { max_sheets: usize::MAX, max_text_bytes: usize::MAX, ..ProseOptions::default() };
    assert_eq!((asked.most_sheets(), asked.most_text()), (10_000, 16 * 1024 * 1024));
    let asked = ProseOptions { max_sheets: 5, max_text_bytes: 100, ..ProseOptions::default() };
    assert_eq!((asked.most_sheets(), asked.most_text()), (5, 100));
}

#[test]
fn a_letter_sheet_is_wider_and_shorter_than_an_a4_one() {
    let size = |paper: Paper| ProseOptions { paper, ..ProseOptions::default() }.size();
    assert_eq!(size(Paper::Letter), (8.5, 11.0));
    let (width, height) = size(Paper::A4);
    assert!((width - 8.268).abs() < 0.001 && (height - 11.693).abs() < 0.001, "{width} by {height}");
}
