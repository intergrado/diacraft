//! The marks of the texts a person reads: a marked text is itself, and a count says what `if n == 1` said.

/// The sentence as the code would choose it without the mark.
fn by_hand(n: usize, page: &str) -> String {
    if n == 1 { format!("{n} shape of {page} was left out") } else { format!("{n} shapes of {page} were left out") }
}

#[test]
fn a_marked_text_is_the_text() {
    const NOTE: &str = crate::said!("the shadows of the shapes are left out");
    assert_eq!(NOTE, "the shadows of the shapes are left out");
}

#[test]
fn a_count_is_the_sentence_of_its_number() {
    for n in [0, 1, 2, 11, 21, 1_000] {
        assert_eq!(
            crate::counted!(n, "{n} shape of {page} was left out", "{n} shapes of {page} were left out", page = "Page-1"),
            by_hand(n, "Page-1")
        );
    }
}

#[test]
fn a_count_takes_its_values_from_variables_too_and_reads_its_number_once() {
    let mut asked = 0;
    let mut count = || {
        asked += 1;
        2_u64
    };
    let page = "Ground floor";
    assert_eq!(crate::counted!(count(), "{n} shape of {page} was left out", "{n} shapes of {page} were left out"), by_hand(2, page));
    assert_eq!(asked, 1);
}

#[test]
fn a_pair_of_a_table_is_its_two_sentences() {
    const PAIR: (&str, &str) = crate::counted!("{n} picture is not shown", "{n} pictures are not shown");
    assert_eq!(PAIR, ("{n} picture is not shown", "{n} pictures are not shown"));
}
