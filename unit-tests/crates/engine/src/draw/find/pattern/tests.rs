use super::width::{kana, width};
use super::*;

/// Every match of `what` in `hay` with the boxes `options`.
fn boxes(what: &str, hay: &str, options: Options) -> Vec<(usize, usize)> {
    let pattern = Pattern::parse(what, options).unwrap();
    let mut out = Vec::new();
    pattern
        .find_in(hay, 0, &mut Work::new(u64::MAX), |s, e| {
            out.push((s, e));
            true
        })
        .unwrap();
    out
}

/// The boxes of a plain search: width and Kana matched, so only case and whole words decide.
fn exact(case: bool, whole: bool) -> Options {
    Options { match_case: case, match_width: true, match_kana: true, whole_words: whole }
}

fn all(what: &str, hay: &str, case: bool, whole: bool) -> Vec<(usize, usize)> {
    boxes(what, hay, exact(case, whole))
}

/// The reader of the search written the slow way: each character of the text as it is compared, with the first and the last place it takes.
fn folded(hay: &str, options: Options) -> Vec<(char, usize, usize)> {
    let text: Vec<char> = hay.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let pair = text.get(i + 1).and_then(|&mark| voiced(text[i], mark)).filter(|_| !options.match_width);
        let (mut c, last) = match pair {
            Some(letter) => (letter, i + 1),
            None => (if options.match_width { text[i] } else { width(text[i]) }, i),
        };
        if !options.match_kana {
            c = kana(c);
        }
        if !options.match_case {
            let mut lower = c.to_lowercase();
            if let (Some(one), None) = (lower.next(), lower.next()) {
                c = one;
            }
        }
        out.push((c, i, last));
        i = last + 1;
    }
    out
}

/// The reference: a match at every character of the slow reader that has the pattern, then the non-overlap and whole-word rules.
fn reference(what: &str, hay: &str, options: Options) -> Vec<(usize, usize)> {
    let pattern = Pattern::parse(what, options).unwrap();
    let text: Vec<char> = hay.chars().collect();
    let units = folded(hay, options);
    let m = pattern.toks.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i + m <= units.len() {
        let here = (0..m).all(|k| tok_matches(pattern.toks[k], units[i + k].0));
        let (start, end) = (units[i].1, units[i + m - 1].2 + 1);
        let prev = start.checked_sub(1).map(|j| text[j]);
        let next = text.get(end).copied();
        if here && (!options.whole_words || (!prev.is_some_and(is_word) && !next.is_some_and(is_word))) {
            out.push((start, end));
            i += m;
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn plain_text_is_found_every_time_and_matches_do_not_overlap() {
    assert_eq!(all("ab", "ab ab xab", true, false), vec![(0, 2), (3, 5), (7, 9)]);
    assert_eq!(all("aa", "aaaaa", true, false), vec![(0, 2), (2, 4)], "the search goes on after a match");
}

#[test]
fn match_case_compares_the_characters_as_they_are() {
    assert_eq!(all("cat", "Cat cat CAT", false, false), vec![(0, 3), (4, 7), (8, 11)]);
    assert_eq!(all("cat", "Cat cat CAT", true, false), vec![(4, 7)]);
    assert_eq!(all("É", "é É", false, false), vec![(0, 1), (2, 3)], "a letter with an accent folds too");
}

/// V6 of the Home tab specification: with Find whole words only, "for" is found in "for forest" once.
#[test]
fn whole_words_only_finds_for_in_for_and_not_in_forest() {
    assert_eq!(all("for", "for forest", false, true), vec![(0, 3)]);
    assert_eq!(all("for", "for forest", false, false), vec![(0, 3), (4, 7)]);
    assert_eq!(all("for", "a_for for_b (for)", false, true), vec![(13, 16)], "an underscore and a digit are word characters, a bracket is not");
    assert_eq!(all("for", "4for for4 for", false, true), vec![(10, 13)]);
}

#[test]
fn the_special_characters_are_the_ones_the_dialog_lists() {
    assert_eq!(all("a^tb", "a\tb ab", true, false), vec![(0, 3)], "a tab");
    assert_eq!(all("a^lb", "a\u{2028}b a\nb", true, false), vec![(0, 3)], "a manual line break is not a paragraph end");
    assert_eq!(all("co^-op", "co\u{ad}op coop", true, false), vec![(0, 5)], "an optional hyphen");
    assert_eq!(all("c^?t", "cat cut ct c\nt", true, false), vec![(0, 3), (4, 7), (11, 14)], "any one character, a line end too");
    assert_eq!(all("2^^3", "2^3 23", true, false), vec![(0, 3)], "a caret");
    assert_eq!(all("a^x", "a^x ax", true, false), vec![(0, 3)], "a caret before another letter is a caret");
    assert_eq!(all("a^", "a^", true, false), vec![(0, 2)], "and a caret at the end");
}

#[test]
fn the_wildcard_and_the_folding_take_the_general_path_and_agree_with_the_reference() {
    let hays = [
        "",
        "x",
        "Hello hello HELLO",
        "aaaa aab aaab",
        "ünï çödé ÜNÏ",
        "a\tb\u{2028}c",
        "🙂a🙂a🙂",
        "for forest For_each (for)",
        "ＡＢＣ　１２３ abc 123",
        "カタカナ ｶﾀｶﾅ かたかな",
        "ガス ｶﾞｽ がす ﾞ ﾟ",
        "ﾊﾟﾊﾞﾊ ｳﾞ ヴ ゔ",
        "ﾞｶﾞﾞｶﾟ ｱﾞ",
        "１０ 1",
        "ぱぱ ﾊﾟﾊﾟ パパ",
    ];
    let whats = [
        "a",
        "aa",
        "aab",
        "h^?llo",
        "^?",
        "ü",
        "ï ç",
        "🙂a",
        "for",
        "^t",
        "b^lc",
        "^^",
        "ＡＢＣ",
        "ガ",
        "ｶﾞ",
        "ﾞ",
        "か^?",
        "ｶ^?",
        "^?ス",
        "ぱ",
        "ａ１",
        "1",
    ];
    for hay in hays {
        for what in whats {
            for bits in 0..16_u8 {
                let options =
                    Options { match_case: bits & 1 != 0, match_width: bits & 2 != 0, match_kana: bits & 4 != 0, whole_words: bits & 8 != 0 };
                assert_eq!(boxes(what, hay, options), reference(what, hay, options), "{what:?} in {hay:?}, {options:?}");
            }
        }
    }
}

/// V75 of the Home tab specification: two widths of letters, digits and the space.
#[test]
fn a_full_width_form_is_the_half_width_one_unless_the_width_is_matched() {
    let hay = "ＡＢＣ　１２３ abc 123";
    let clear = Options::default();
    let wide = Options { match_width: true, ..clear };
    let cased = Options { match_case: true, ..clear };
    let both = Options { match_width: true, match_case: true, ..clear };
    assert_eq!(boxes("abc 123", hay, clear), [(0, 7), (8, 15)]);
    assert_eq!(boxes("abc 123", hay, wide), [(8, 15)]);
    assert_eq!(boxes("ＡＢＣ　１２３", hay, wide), [(0, 7)]);
    assert_eq!(boxes("ABC 123", hay, cased), [(0, 7)]);
    assert_eq!(boxes("ABC 123", hay, both), Vec::<(usize, usize)>::new());
}

/// The three scripts of one word, with each box alone.
#[test]
fn hiragana_and_katakana_and_half_width_katakana_are_one_word_unless_a_box_says_so() {
    let hay = "カタカナ ｶﾀｶﾅ かたかな";
    let clear = Options::default();
    let kana_only = Options { match_kana: true, ..clear };
    let width_only = Options { match_width: true, ..clear };
    let both = Options { match_kana: true, match_width: true, ..clear };
    for what in ["カタカナ", "ｶﾀｶﾅ", "かたかな"] {
        assert_eq!(boxes(what, hay, clear), [(0, 4), (5, 9), (10, 14)], "{what}");
    }
    assert_eq!(boxes("かたかな", hay, kana_only), [(10, 14)]);
    for what in ["カタカナ", "ｶﾀｶﾅ"] {
        assert_eq!(boxes(what, hay, kana_only), [(0, 4), (5, 9)], "{what}");
    }
    for what in ["かたかな", "カタカナ"] {
        assert_eq!(boxes(what, hay, width_only), [(0, 4), (10, 14)], "{what}");
    }
    assert_eq!(boxes("ｶﾀｶﾅ", hay, width_only), [(5, 9)]);
    assert_eq!(boxes("カタカナ", hay, both), [(0, 4)]);
    assert_eq!(boxes("ｶﾀｶﾅ", hay, both), [(5, 9)]);
    assert_eq!(boxes("かたかな", hay, both), [(10, 14)]);
}

/// A half-width letter and its sound mark are one character while the width is not matched.
#[test]
fn a_half_width_letter_and_its_sound_mark_are_one_character() {
    let hay = "ガス ｶﾞｽ がす";
    let clear = Options::default();
    let want = [(0, 2), (3, 6), (7, 9)];
    assert_eq!(boxes("ガス", hay, clear), want);
    assert_eq!(boxes("ガス", hay, Options { whole_words: true, ..clear }), want);
    assert_eq!(boxes("^?ス", hay, clear), want);
    assert_eq!(boxes("カ", hay, clear), Vec::<(usize, usize)>::new());
    assert_eq!(boxes("ﾞ", hay, clear), Vec::<(usize, usize)>::new());
    assert_eq!(boxes("ガス", hay, Options { match_kana: true, ..clear }), [(0, 2), (3, 6)]);
    let wide = Options { match_width: true, ..clear };
    assert_eq!(boxes("ガス", hay, wide), [(0, 2), (7, 9)]);
    assert_eq!(boxes("ﾞ", hay, wide), [(4, 5)]);
    assert_eq!(boxes("ｶ", hay, wide), [(3, 4)]);
    assert_eq!(boxes("ゔ", "ｳﾞ ヴ ゔ", clear), [(0, 2), (3, 4), (5, 6)]);
}

/// A full-width digit is a word character, and so is a half-width letter before its mark.
#[test]
fn whole_words_looks_at_the_characters_on_either_side_as_they_are_kept() {
    let clear = Options::default();
    let whole = Options { whole_words: true, ..clear };
    assert_eq!(boxes("1", "１０ 1", clear), [(0, 1), (3, 4)]);
    assert_eq!(boxes("1", "１０ 1", whole), [(3, 4)]);
    assert_eq!(boxes("ス", "ｶﾞｽ", whole), Vec::<(usize, usize)>::new(), "the mark before the match is a word character");
}

#[test]
fn a_start_between_a_letter_and_its_mark_goes_on_after_the_mark() {
    let found = |options: Options, from: usize| {
        let pattern = Pattern::parse("^?", options).unwrap();
        let mut got = Vec::new();
        pattern
            .find_in("ｶﾞｽ", from, &mut Work::new(u64::MAX), |s, e| {
                got.push((s, e));
                true
            })
            .unwrap();
        got
    };
    assert_eq!(found(Options::default(), 0), [(0, 2), (2, 3)]);
    assert_eq!(found(Options::default(), 1), [(2, 3)], "one is between the letter and the mark");
    assert_eq!(found(Options::default(), 2), [(2, 3)]);
    assert_eq!(found(Options { match_width: true, ..Options::default() }, 1), [(1, 2), (2, 3)], "with the width matched they are two");
}

#[test]
fn a_wildcard_ends_the_run_before_it() {
    assert_eq!(boxes("ｶ^?", "ｶｽ ｶﾞｽ", Options::default()), [(0, 2)], "a letter and any one character, not the letter with its mark");
    assert_eq!(
        boxes("ｶ^?", "ｶﾞ", Options::default()),
        Vec::<(usize, usize)>::new(),
        "the letter with its mark is one character, and nothing follows it"
    );
}

#[test]
fn a_search_can_start_part_way_and_counts_characters_not_bytes() {
    let pattern = Pattern::parse("é", exact(true, false)).unwrap();
    let hay = "éaéaé";
    for (from, want) in
        [(0, vec![(0, 1), (2, 3), (4, 5)]), (1, vec![(2, 3), (4, 5)]), (2, vec![(2, 3), (4, 5)]), (3, vec![(4, 5)]), (5, vec![]), (9, vec![])]
    {
        let mut got = Vec::new();
        pattern
            .find_in(hay, from, &mut Work::new(u64::MAX), |s, e| {
                got.push((s, e));
                true
            })
            .unwrap();
        assert_eq!(got, want, "from {from}");
    }
    // From part-way, the character before the start is the one a whole-word check looks at.
    let word = Pattern::parse("for", exact(true, true)).unwrap();
    let mut got = Vec::new();
    word.find_in("xfor for", 1, &mut Work::new(u64::MAX), |s, e| {
        got.push((s, e));
        true
    })
    .unwrap();
    assert_eq!(got, vec![(5, 8)], "the f at 1 follows an x, so it is not a whole word");
}

#[test]
fn the_search_stops_when_the_caller_says_so() {
    let pattern = Pattern::parse("a", exact(true, false)).unwrap();
    let mut seen = 0;
    pattern
        .find_in("aaaaaaaa", 0, &mut Work::new(u64::MAX), |_, _| {
            seen += 1;
            seen < 3
        })
        .unwrap();
    assert_eq!(seen, 3);
}

#[test]
fn an_empty_or_too_long_pattern_is_refused_in_words() {
    assert_eq!(Pattern::parse("", exact(true, false)).unwrap_err(), "`what` must hold something to find");
    let long = "a".repeat(MAX_PATTERN_CHARS + 1);
    assert_eq!(Pattern::parse(&long, exact(true, false)).unwrap_err(), format!("`what` must be at most {MAX_PATTERN_CHARS} characters"));
    assert_eq!(Pattern::parse(&"a".repeat(MAX_PATTERN_CHARS), exact(true, false)).unwrap().len(), MAX_PATTERN_CHARS);
}

/// Counted, not timed: the worst text for the plain loop (the pattern's first character over and over, then a miss) is charged for what it costs, so the budget
/// stops it, and the cost is the text's length times the pattern's at most.
#[test]
fn a_hostile_pattern_and_text_are_charged_for_the_work_and_stopped_by_the_budget() {
    let hay = "a".repeat(100_000);
    let pattern = Pattern::parse(&format!("{}b", "a".repeat(999)), Options::default()).unwrap();
    let mut work = Work::new(10_000_000);
    let out = pattern.find_in(&hay, 0, &mut work, |_, _| true);
    assert_eq!(out, Err(Refused), "100,000 x 1,000 comparisons pass ten million steps");
    assert!(work.used() > 10_000_000 && work.used() < 10_000_000 + 2_000, "the charge stops where the limit is passed: {}", work.used());
    // The same text with a short pattern costs a few steps for each character.
    let mut work = Work::new(u64::MAX);
    Pattern::parse("ab", Options::default()).unwrap().find_in(&hay, 0, &mut work, |_, _| true).unwrap();
    assert!(work.used() <= 3 * 100_000, "{}", work.used());
}

/// The plain case is linear: `str::find` goes through ten megabytes charging about a step for each byte, and finds every match.
#[test]
fn the_plain_case_is_charged_by_bytes_and_finds_every_match_in_ten_megabytes() {
    let hay = format!("{}needle", "x".repeat(10 * 1024 * 1024));
    let pattern = Pattern::parse("needle", exact(true, false)).unwrap();
    let mut work = Work::new(u64::MAX);
    let mut got = Vec::new();
    pattern
        .find_in(&hay, 0, &mut work, |s, e| {
            got.push((s, e));
            true
        })
        .unwrap();
    assert_eq!(got, vec![(10 * 1024 * 1024, 10 * 1024 * 1024 + 6)]);
    assert!(work.used() <= 10 * 1024 * 1024 + 64, "about a step for each byte: {}", work.used());
}
