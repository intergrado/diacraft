//! What a picture's choices take at the ends of their ranges, where a text is long.

use super::*;

/// The most shapes of a list, and one more.
#[test]
fn a_list_of_more_shapes_than_the_most_is_refused() {
    let list = |count: usize| vec!["7"; count].join(",");
    assert_eq!(ids(&list(MOST_SHAPES)).map(|ids| ids.len()), Some(MOST_SHAPES));
    assert_eq!(ids(&list(MOST_SHAPES + 1)), None);
}

/// Every text of up to four characters of a few kinds: a list is whole numbers in their order, one at the least between any two commas and at each end.
#[test]
fn a_list_of_shapes_is_whole_numbers_with_one_comma_between_any_two() {
    const KINDS: [char; 7] = ['0', '1', '9', ',', 'x', '+', ' '];
    let (mut taken, mut refused) = (0, 0);
    for count in 0..=4_u32 {
        for number in 0..KINDS.len().pow(count) {
            let text: String = (0..count).map(|at| KINDS[number / KINDS.len().pow(at) % KINDS.len()]).collect();
            let pieces: Vec<&str> = text.split(',').collect();
            let due = pieces.iter().all(|piece| !piece.is_empty() && !piece.contains(['x', '+', ' ']));
            let got = ids(&text);
            assert_eq!(got.is_some(), due, "{text:?}");
            if let Some(got) = got {
                // Written again, the numbers are the text but for the zeros before them.
                let plain: Vec<String> = pieces.iter().map(|piece| format!("{}", piece.parse::<u64>().unwrap())).collect();
                assert_eq!(got.iter().map(u32::to_string).collect::<Vec<_>>(), plain, "{text:?}");
                taken += 1;
            } else {
                refused += 1;
            }
        }
    }
    assert!(taken > 100 && refused > 1_000, "{taken} taken, {refused} refused");
}

/// A side of so many digits that it is past the numbers there are, and one so small that it is 0.
#[test]
fn a_side_that_is_no_size_as_a_number_is_refused() {
    let (long, small) = ("9".repeat(400), format!("0.{}1", "0".repeat(400)));
    for side in [long.as_str(), small.as_str(), "0", ".", ""] {
        assert_eq!(sides(&format!("{side}x10")), None);
        assert_eq!(sides(&format!("10x{side}in")), None);
    }
    assert_eq!(sides("10x.5in"), Some((10.0, 0.5, "in")));
    assert_eq!(sides("00012X3.25"), Some((12.0, 3.25, "px")));
}
