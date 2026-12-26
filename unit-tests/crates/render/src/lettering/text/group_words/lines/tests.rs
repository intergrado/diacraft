use super::*;

fn lines(widths: &[f64], room: f64, before: f64) -> Lines {
    Lines { widths: widths.to_vec(), room: (0.0, room), before, head: 1.0, size: 0.2 }
}

/// The widths of the lines, in shares of the letters' size.
fn in_ems(text: &str, room: f64) -> Vec<f64> {
    Lines::widths(text, 0.2, room * 0.2).iter().map(|wide| (wide / 0.2 * 1_000.0).round() / 1_000.0).collect()
}

#[test]
fn a_line_is_as_wide_as_its_letters_and_wraps_between_words() {
    assert_eq!(in_ems("Word", 9.0), [2.32]);
    assert_eq!(in_ems("Word word", 9.0), [4.92]);
    assert_eq!(in_ems("Word word", 4.0), [2.32, 2.32]);
    assert_eq!(in_ems("one\n\ntwo", 9.0), [1.65, 0.0, 1.71], "a line each paragraph");
    // A block that is as wide as its words by their own measure is one line, though the letters are reckoned a little wider.
    assert_eq!(in_ems("Word word", 4.8), [4.92]);
}

#[test]
fn a_word_wider_than_a_line_is_cut_and_no_text_is_the_first_letter() {
    assert_eq!(in_ems("aaaaaaaaaa", 2.0), [2.0, 2.0, 1.5]);
    assert_eq!(in_ems("aaaaaaaaaa", 0.0), [5.5], "no room says no bound");
    assert_eq!(in_ems("", 9.0), [0.55]);
}

#[test]
fn the_places_lie_over_the_letters_of_every_line_where_the_block_sets_them() {
    for (before, left) in [(0.0, 0.0), (0.5, 0.75), (1.0, 1.5)] {
        let places = lines(&[0.5, 0.5], 2.0, before).places();
        assert!(places.len() > 200 && places.len() <= MAX_PLACES, "{}", places.len());
        assert!(places.iter().all(|(u, _)| (left..=left + 0.5).contains(u)), "from {left}");
        // Capitals of 0.2 inches in lines of 0.24, the first from 0.036 below the top.
        assert!(places.iter().all(|(_, v)| (0.82..=0.964).contains(v) || (0.58..=0.724).contains(v)), "{places:?}");
        let first = places.iter().filter(|(_, v)| *v > 0.8).count();
        assert_eq!(first * 2, places.len(), "as many on each line");
    }
}

#[test]
fn a_text_of_any_length_has_no_more_places_and_hostile_numbers_have_none() {
    let long = Lines::widths(&"word ".repeat(800), 0.2, 2.0);
    assert!(long.len() > 50);
    let places = lines(&long, 2.0, 0.5).places();
    assert!(places.len() > 200 && places.len() <= MAX_PLACES, "{}", places.len());
    let lowest = places.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    assert!(lowest < 1.0 - Lines::height(long.len() - 10, 0.2), "they reach the last lines: {lowest}");
    for size in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        assert!(Lines { size, ..lines(&[size], 2.0, 0.5) }.places().is_empty(), "{size}");
    }
    assert!(Lines::widths(&"a".repeat(MAX_COUNTED), 1.0e300, 1.0e-300).len() <= MAX_COUNTED + 1);
}
