use super::*;

/// The start or the end tag of the link `link` at `at`, the `seq`th element.
fn end(link: usize, closes: bool, at: usize, seq: usize) -> Zero {
    let end = LinkEnd { link, closes, again: false, bound: Bound::Anywhere };
    Zero { bytes: (seq * 10, seq * 10 + 5), at, len: 0, field: None, scope: 0, seq, between: false, shown: None, link: Some(end), back: None }
}

fn mark(at: usize, seq: usize) -> Zero {
    Zero { link: None, ..end(0, false, at, seq) }
}

fn field(at: usize, len: usize, seq: usize) -> Zero {
    Zero { len, field: Some("title"), ..mark(at, seq) }
}

fn order(zeros: &[Zero]) -> Vec<usize> {
    zeros.iter().map(|z| z.seq).collect()
}

/// What stood in a link and what stood beside it stay so where they are at one place, in whatever order the links come to stand in.
#[test]
fn the_ends_of_links_at_one_place_stand_in_an_order_that_nests() {
    let mut zeros = vec![mark(2, 0), end(1, false, 2, 1), mark(2, 2), mark(5, 3), end(1, true, 5, 4), mark(5, 5)];
    super::super::arrange(&mut zeros, 9);
    assert_eq!(order(&zeros), [0, 1, 2, 3, 4, 5], "as they stood");
    // The second link stood before the first in the file, and touches it now from the other side: it opens after the first closes.
    let mut zeros = vec![end(0, false, 5, 0), end(0, true, 8, 1), mark(5, 2), end(3, false, 2, 3), end(3, true, 5, 4)];
    super::super::arrange(&mut zeros, 9);
    assert_eq!(order(&zeros), [3, 4, 2, 0, 1]);
    // An end that comes to a place where a field begins stands before the field.
    let mut zeros = vec![field(3, 2, 0), end(1, false, 1, 1), end(1, true, 3, 2)];
    super::super::arrange(&mut zeros, 9);
    assert_eq!(order(&zeros), [1, 2, 0]);
}

/// A link whose two ends fall among the characters of a kept field has no character left, and goes.
#[test]
fn a_link_with_no_character_is_taken_out() {
    let mut zeros = vec![field(2, 4, 0), end(1, false, 3, 1), end(1, true, 5, 2), end(3, false, 6, 3), end(3, true, 8, 4)];
    super::super::arrange(&mut zeros, usize::MAX);
    assert_eq!(without_empty(&mut zeros), 1);
    assert_eq!(order(&zeros), [0, 3, 4]);
    assert_eq!(without_empty(&mut zeros), 0);
}

/// A divided link is told from the first part on, each part in its paragraph, and one that is lost is counted.
#[test]
fn a_link_lands_as_two_ends_in_each_paragraph_it_is_in() {
    let anchors = HashMap::from([(4, vec![end(0, false, 4, 0), end(0, true, 13, 1)])]);
    let land = |new: &[(usize, &str)]| {
        let block = Block { old: &[(4, "See this page first")], new, old_fields: &[], new_fields: &[], before: None, after: None };
        let mut landed = Vec::new();
        let lost = land_links(&block, &anchors, &mut 0, &mut landed).unwrap();
        let told = landed.iter().map(|l| (l.target, l.zero.at, l.zero.link.unwrap().closes, l.zero.link.unwrap().again)).collect::<Vec<_>>();
        (told, lost, held_bytes(&block, &anchors))
    };
    let (seven, eight) = (Target::New(7), Target::New(8));
    let divided = vec![(seven, 4, false, false), (seven, 8, true, false), (eight, 0, false, true), (eight, 4, true, true)];
    assert_eq!(land(&[(7, "See this"), (8, "page first")]), (divided, 0, 20 + 9 + 11));
    assert_eq!(land(&[(7, "Nothing of it")]), (vec![], 1, 20 + 14));
    assert_eq!(land(&[]), (vec![], 0, 20));
    let block = Block { old: &[(5, "x")], new: &[], old_fields: &[], new_fields: &[], before: None, after: None };
    assert_eq!(held_bytes(&block, &anchors), 0, "no link, no text is held");
}
