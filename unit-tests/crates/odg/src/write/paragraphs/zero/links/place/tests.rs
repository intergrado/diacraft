use super::*;

/// The links at `at` (their paragraph, from and to) of the paragraphs `old`, placed in `new`: each as the words it is on, by paragraph.
fn placed(old: &[&str], new: &[&str], at: &[(usize, usize, usize)]) -> Vec<Result<Vec<(usize, String)>, PlacedLink>> {
    let links: Vec<LinkPlace> = at.iter().map(|&(paragraph, from, to)| LinkPlace { paragraph, from, to }).collect();
    let words = |at: LinkPlace| (at.paragraph, new[at.paragraph].chars().skip(at.from).take(at.to - at.from).collect::<String>());
    let one = |link| if let PlacedLink::At(parts) = link { Ok(parts.into_iter().map(words).collect()) } else { Err(link) };
    place_links(old, new, &links, &mut 0).unwrap().into_iter().map(one).collect()
}

/// The words of the one link of a text of one paragraph.
fn one(old: &str, (from, to): (usize, usize), new: &str) -> Result<String, PlacedLink> {
    let mut all = placed(&[old], &[new], &[(0, from, to)]);
    all.pop().unwrap().map(|parts| parts.into_iter().map(|(_, words)| words).collect::<Vec<_>>().join("|"))
}

/// "See this page first", with "this page" (4 to 13) the link: each row of the rule.
#[test]
fn each_row_of_the_rule() {
    let link = |new: &str| one("See this page first", (4, 13), new);
    let at = |words: &str| Ok(words.to_owned());
    for (new, expected) in [
        ("See this page first", at("this page")),
        ("Go see this page first", at("this page")),
        ("See Xthis page first", at("this page")),
        ("See tthis page first", at("this page")),
        ("See this pageX first", at("this page")),
        ("See this pagee first", at("this page")),
        ("See this web page first", at("this web page")),
        ("See this first", at("this")),
        ("See that site first", at("that site")),
        ("See  first", Err(PlacedLink::Gone)),
        ("See first", Err(PlacedLink::Gone)),
        ("See", Err(PlacedLink::Gone)),
        ("", Err(PlacedLink::Gone)),
        ("Now read this page, please", at("this page")),
        ("this page", at("this page")),
        ("Nothing of it", Err(PlacedLink::Lost)),
    ] {
        assert_eq!(link(new), expected, "{new:?}");
    }
}

/// What is left of a link at one end of the change is whole words of it: "th" of "this" and "that" is nothing of the link.
#[test]
fn what_is_left_of_a_link_is_whole_words() {
    let link = |new: &str| one("See this page first", (4, 13), new);
    assert_eq!(link("See that one now"), Err(PlacedLink::Lost), "the texts share `See th`");
    assert_eq!(link("See this other thing now"), Ok("this".to_owned()), "and here `See this `, of which the space is no word");
    assert_eq!(link("Read any page first"), Ok("page".to_owned()), "the same at its end");
    assert_eq!(link("Read a homepage first"), Err(PlacedLink::Lost), "`page` ends another word");
}

/// The words are looked for as whole words, unless the link itself began or ended inside one, and in a script that writes no spaces anywhere.
#[test]
fn a_links_words_are_whole_words_where_they_were() {
    assert_eq!(one("x here y", (2, 6), "z there w"), Err(PlacedLink::Lost));
    assert_eq!(one("x here y", (2, 6), "z here, w"), Ok("here".to_owned()));
    // "page" of "pages".
    assert_eq!(one("x pages y", (2, 6), "z pages w"), Ok("page".to_owned()));
    assert_eq!(one("x pages y", (2, 6), "z homepages w"), Err(PlacedLink::Lost), "its start was the start of a word");
    assert_eq!(one("看这里吧", (1, 3), "请到这里来"), Ok("这里".to_owned()));
}

/// The same one of its words, when the changed stretches hold them equally often.
#[test]
fn a_link_goes_to_the_same_one_of_its_words() {
    let second = |new: &str| {
        let links = [LinkPlace { paragraph: 0, from: 11, to: 15 }];
        place_links(&["go here or here now"], &[new], &links, &mut 0).unwrap()
    };
    assert_eq!(second("come here and here then"), [PlacedLink::At(vec![LinkPlace { paragraph: 0, from: 14, to: 18 }])]);
    for new in ["come here and there then", "come here, here and here then", "come away then"] {
        assert_eq!(second(new), [PlacedLink::Lost], "{new}");
    }
}

/// A line break in a link divides it, and one that joins paragraphs leaves each on its words. No part is empty.
#[test]
fn a_link_is_divided_by_a_line_break_and_never_stands_round_nothing() {
    let part = |paragraph: usize, words: &str| (paragraph, words.to_owned());
    assert_eq!(placed(&["See this page first"], &["See this", "page first"], &[(0, 4, 13)]), [Ok(vec![part(0, "this"), part(1, "page")])]);
    assert_eq!(placed(&["See this page first"], &["See ", "this page", " first"], &[(0, 4, 13)]), [Ok(vec![part(1, "this page")])]);
    assert_eq!(placed(&["a one b"], &["a on", "", "e b"], &[(0, 2, 5)]), [Ok(vec![part(0, "on"), part(2, "e")])], "an empty paragraph has no part");
    assert_eq!(placed(&["a x b"], &["a ", " b"], &[(0, 2, 3)]), [Err(PlacedLink::Lost)], "a line break in the place of its only letter");
    let two = placed(&["one alpha", "beta two"], &["one alpha, beta two"], &[(0, 4, 9), (1, 0, 4)]);
    assert_eq!(two, [Ok(vec![part(0, "alpha")]), Ok(vec![part(0, "beta")])]);
    assert_eq!(placed(&["one alpha", "beta two"], &[], &[(0, 4, 9), (1, 0, 4)]), [Err(PlacedLink::Gone), Err(PlacedLink::Gone)]);
}

/// Line breaks put in by one edit, with no other change, divide every link among the paragraphs its characters reach, keeping all of them.
#[test]
fn breaks_put_in_by_one_edit_keep_every_character_of_each_link() {
    let part = |paragraph: usize, words: &str| (paragraph, words.to_owned());
    let two = |new: &[&str]| placed(&["See the page and the site"], new, &[(0, 4, 12), (0, 17, 25)]);
    assert_eq!(
        two(&["See the p", "age and the s", "ite"]),
        [Ok(vec![part(0, "the p"), part(1, "age")]), Ok(vec![part(1, "the s"), part(2, "ite")])],
        "two breaks, one inside each link"
    );
    assert_eq!(
        two(&["See th", "e page and th", "e s", "ite"]),
        [Ok(vec![part(0, "th"), part(1, "e page")]), Ok(vec![part(1, "th"), part(2, "e s"), part(3, "ite")])],
        "three breaks, two of them inside the second link"
    );
    assert_eq!(
        two(&["See ", "the page and the site"]),
        [Ok(vec![part(1, "the page")]), Ok(vec![part(1, "the site")])],
        "a break at the first character of the first link"
    );
    assert_eq!(
        two(&["See the page", " and the site"]),
        [Ok(vec![part(0, "the page")]), Ok(vec![part(1, "the site")])],
        "a break right after the last character of the first link"
    );
    assert_eq!(
        placed(&["See the page"], &["See the p", "", "age"], &[(0, 4, 12)]),
        [Ok(vec![part(0, "the p"), part(2, "age")])],
        "an empty paragraph has no part of the link"
    );
}

/// Line breaks taken out by one edit, with no other change, keep every character of every link and join the links at the break.
#[test]
fn breaks_taken_out_by_one_edit_keep_every_character_of_each_link() {
    let part = |paragraph: usize, words: &str| (paragraph, words.to_owned());
    let two = placed(&["one alpha", "beta two"], &["one alphabeta two"], &[(0, 4, 9), (1, 0, 8)]);
    assert_eq!(two, [Ok(vec![part(0, "alpha")]), Ok(vec![part(0, "beta two")])], "each link ends at its paragraph's break");
    let four = placed(&["See the p", "age and the s", "ite"], &["See the page and the site"], &[(0, 4, 9), (1, 0, 3), (1, 8, 13), (2, 0, 3)]);
    assert_eq!(four, [Ok(vec![part(0, "the p")]), Ok(vec![part(0, "age")]), Ok(vec![part(0, "the s")]), Ok(vec![part(0, "ite")]),]);
}

/// A changed stretch that holds line breaks and another change is placed as its words and the whole words at its shared ends are.
#[test]
fn breaks_with_another_change_are_placed_by_words_and_shared_ends() {
    let part = |paragraph: usize, words: &str| (paragraph, words.to_owned());
    let all = placed(&["See the page and the site"], &["See the p", "age or the s", "ite"], &[(0, 4, 12), (0, 17, 25)]);
    assert_eq!(all, [Ok(vec![part(0, "the p")]), Ok(vec![part(2, "ite")])]);
}

/// Links that a hostile caller gives over each other, empty, turned round or outside the text are gone, and the others are placed.
#[test]
fn links_that_are_none_are_gone() {
    let at = [(0, 4, 13), (0, 6, 8), (0, 4, 4), (0, 13, 4), (7, 0, 3), (0, 90, 99), (0, 14, 99)];
    let all = placed(&["See this page first"], &["See this page first"], &at);
    assert_eq!(all[0], Ok(vec![(0, "this page".to_owned())]));
    assert!(all[1..6].iter().all(|link| *link == Err(PlacedLink::Gone)), "{all:?}");
    assert_eq!(all[6], Ok(vec![(0, "first".to_owned())]));
    assert_eq!(placed(&[], &["x"], &[(0, 0, 1)]), [Err(PlacedLink::Gone)]);
}

/// Of two links that would stand on the same characters, the one that surely has them stays: the second `ab` of three goes.
#[test]
fn two_links_never_stand_on_the_same_characters() {
    let all = placed(&["xabab"], &["xab"], &[(0, 1, 3), (0, 3, 5)]);
    assert_eq!(all, [Ok(vec![(0, "ab".to_owned())]), Err(PlacedLink::Gone)]);
    let all = placed(&["Go to this page or that page now"], &["Go to that page now"], &[(0, 6, 15), (0, 19, 28)]);
    assert_eq!(all, [Err(PlacedLink::Gone), Ok(vec![(0, "that page".to_owned())])], "the first shares `th` with it");
}

/// Every pair of short texts over two letters and a space, with every pair of links: the places are in the text, in order, apart and not empty, and a link that lies in what the texts share keeps its words.
#[test]
fn every_pair_of_short_texts_gives_places_that_are_in_the_text_apart_and_not_empty() {
    let mut texts = vec![String::new()];
    for length in 1..=4 {
        let longer: Vec<String> = texts.iter().filter(|t| t.len() == length - 1).flat_map(|t| ["a", "b", " "].map(|c| format!("{t}{c}"))).collect();
        texts.extend(longer);
    }
    for old in &texts {
        for new in &texts {
            for (middle, end) in (0..old.len()).flat_map(|m| (m + 1..=old.len()).map(move |e| (m, e))) {
                let links = [(0, middle), (middle, end)].map(|(from, to)| LinkPlace { paragraph: 0, from, to });
                let all = place_links(&[old.as_str()], &[new.as_str()], &links, &mut 0).unwrap();
                let mut spans: Vec<(usize, usize)> = Vec::new();
                for (link, placed) in links.iter().zip(&all) {
                    if let PlacedLink::At(parts) = placed {
                        assert_eq!(parts.len(), 1);
                        spans.push((parts[0].from, parts[0].to));
                        assert!(parts[0].from < parts[0].to && parts[0].to <= new.len(), "{old:?} {new:?} {links:?} {all:?}");
                    }
                    if old == new && link.from < link.to {
                        assert_eq!(*placed, PlacedLink::At(vec![*link]));
                    }
                }
                spans.sort_unstable();
                assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0), "{old:?} {new:?} {links:?} {all:?}");
            }
        }
    }
}
