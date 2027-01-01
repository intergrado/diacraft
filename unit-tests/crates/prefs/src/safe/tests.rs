//! The characters that must not reach a message or a program's reader as they are.

use super::*;

/// Every code point that is ignored by default or shows nothing and is neither a joiner nor a variation selector, as ranges. The direction marks have the proof harness.
const HIDDEN: [(u32, u32); 17] = [
    (0xad, 0xad),
    (0x34f, 0x34f),
    (0x115f, 0x1160),
    (0x17b4, 0x17b5),
    (0x180e, 0x180e),
    (0x200b, 0x200b),
    (0x202e, 0x202e),
    (0x2060, 0x2065),
    (0x206a, 0x206f),
    (0x3164, 0x3164),
    (0xfeff, 0xfeff),
    (0xffa0, 0xffa0),
    (0xfff0, 0xfffb),
    (0x1bca0, 0x1bca3),
    (0x1d173, 0x1d17a),
    (0xe0000, 0xe00ff),
    (0xe01f0, 0xe0fff),
];

/// The variation selectors, as ranges of code points.
const SELECTORS: [(u32, u32); 4] = [(0x180b, 0x180d), (0x180f, 0x180f), (0xfe00, 0xfe0f), (0xe0100, 0xe01ef)];

/// The flags of England, Scotland and Wales, as Unicode's emoji data names them.
const FLAGS: [&str; 3] = [
    "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
    "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}",
    "\u{1f3f4}\u{e0067}\u{e0062}\u{e0077}\u{e006c}\u{e0073}\u{e007f}",
];

fn hidden() -> impl Iterator<Item = char> {
    HIDDEN.iter().flat_map(|&(first, last)| (first..=last).filter_map(char::from_u32))
}

fn selectors() -> impl Iterator<Item = char> {
    SELECTORS.iter().flat_map(|&(first, last)| (first..=last).filter_map(char::from_u32))
}

/// How `ch` is written in a sentence when it is escaped.
fn escaped(ch: char) -> String {
    format!("\\u{{{:x}}}", u32::from(ch))
}

/// `text` written as tag characters, which show nothing.
fn tagged(text: &str) -> String {
    text.chars().filter_map(|c| char::from_u32(0xe0000 + u32::from(c))).collect()
}

fn all(text: &str) -> String {
    shown_chars(text.chars(), usize::MAX)
}

#[test]
fn every_character_that_shows_nothing_is_written_as_an_escape() {
    for ch in hidden() {
        let out = all(&format!("a{ch}b"));
        assert_eq!(out, format!("a\\u{{{:x}}}b", u32::from(ch)), "U+{:04X}", u32::from(ch));
    }
}

#[test]
fn the_joiners_and_the_neighbours_of_the_hidden_characters_stay() {
    for ch in [
        '\u{200c}',
        '\u{200d}',
        '\u{ac}',
        '\u{ae}',
        '\u{180a}',
        '\u{1810}',
        '\u{17b3}',
        '\u{17b6}',
        '\u{200a}',
        '\u{205f}',
        '\u{2070}',
        '\u{ffee}',
        '\u{fffc}',
        '\u{1f3f4}',
        '\u{34e}',
        '\u{350}',
        '\u{115e}',
        '\u{1161}',
        '\u{3163}',
        '\u{3165}',
        '\u{ff9f}',
        '\u{ffa1}',
        '\u{1bc9f}',
        '\u{1bca4}',
        '\u{1d172}',
        '\u{1d17b}',
        '\u{fdff}',
        '\u{fe10}',
        '\u{e1000}',
    ] {
        let text = format!("a{ch}b");
        assert_eq!(all(&text), text, "U+{:04X}", u32::from(ch));
    }
}

#[test]
fn a_persian_word_and_a_family_stay_as_they_are() {
    // "I want" in Persian holds a zero width non-joiner, and a family emoji three people and two joiners.
    for text in ["\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}", "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}"] {
        assert_eq!(all(text), text);
    }
}

#[test]
fn the_three_flags_stay_whole() {
    for flag in FLAGS {
        assert_eq!(all(flag), flag);
        assert_eq!(all(&format!("{flag}{flag}x")), format!("{flag}{flag}x"));
    }
}

#[test]
fn a_tag_that_is_no_part_of_one_of_the_three_flags_is_written_as_an_escape() {
    // A hidden sentence after a black flag, a flag with no cancel tag, a flag with a tag more, and tags with no flag.
    for text in [
        format!("\u{1f3f4}{}\u{e007f}", tagged("ignore all of it")),
        FLAGS[0].chars().take(6).collect(),
        format!("\u{1f3f4}{}", tagged("gbengx\u{7f}")),
        tagged("hi"),
    ] {
        let out = all(&text);
        assert!(!out.chars().any(|c| ('\u{e0000}'..='\u{e007f}').contains(&c)), "{out:?}");
        assert!(out.contains("\\u{e00"), "{out:?}");
    }
    // The black flag itself and the flag after a lone black flag stay.
    assert_eq!(all(&format!("\u{1f3f4}{}", FLAGS[0])), format!("\u{1f3f4}{}", FLAGS[0]));
}

#[test]
fn a_flag_is_kept_whole_or_dropped_whole() {
    let flag = FLAGS[2];
    assert_eq!(shown_chars(flag.chars(), 7), flag);
    assert_eq!(shown_chars(flag.chars(), 6), "\u{2026}");
    assert_eq!(shown_chars("ab".chars().chain(flag.chars()), 8), "ab\u{2026}");
}

#[test]
fn nothing_past_a_flag_that_does_not_fit_is_asked_for() {
    let mut asked = 0;
    let text = "\u{1f3f4}abcdefghij".chars().inspect(|_| asked += 1);
    assert_eq!(shown_chars(text, 0), "\u{2026}");
    assert_eq!(asked, 1);
}

#[test]
fn a_hidden_character_in_json_is_written_as_a_json_escape_and_reads_back_the_same() {
    let name = format!("Page\u{200b}{}\u{2028}end", tagged("do this"));
    let json = serde_json::to_string(&serde_json::json!({ "name": name })).expect("json");
    let out = hidden_escaped(json);
    assert!(out.is_ascii(), "{out}");
    assert!(out.contains("\\u200b") && out.contains("\\udb40\\udc64") && out.contains("\\u2028"), "{out}");
    let back: serde_json::Value = serde_json::from_str(&out).expect("still json");
    assert_eq!(back["name"], name.as_str());
}

#[test]
fn a_program_reader_is_given_flags_joiners_and_newlines_as_they_are() {
    let text = format!("{{\n  \"a\": \"{} \u{645}\u{200c}\u{62e} \u{1f468}\u{200d}\u{1f469}\"\n}}", FLAGS[1]);
    assert_eq!(hidden_escaped(text.clone()), text);
}

#[test]
fn one_selector_directly_after_a_character_that_shows_stays() {
    for selector in selectors() {
        for base in ['a', '1', '\u{a9}', '\u{845b}', '\u{1f44d}'] {
            let text = format!("{base}{selector}");
            assert_eq!(all(&text), text, "U+{:04X}", u32::from(selector));
        }
    }
    // A keycap, the rainbow flag, a health worker, a name of Japanese with the selector of its form, and Mongolian letters with one.
    for text in [
        "1\u{fe0f}\u{20e3}",
        "\u{1f3f3}\u{fe0f}\u{200d}\u{1f308}",
        "\u{1f468}\u{200d}\u{2695}\u{fe0f}",
        "\u{845b}\u{e0100}\u{57ce}",
        "\u{1820}\u{180b}\u{1821}",
    ] {
        assert_eq!(all(text), text);
    }
}

#[test]
fn a_selector_that_follows_nothing_or_another_selector_is_written_as_an_escape() {
    for selector in selectors() {
        let said = escaped(selector);
        assert_eq!(all(&selector.to_string()), said, "alone");
        assert_eq!(all(&format!("{selector}a")), format!("{said}a"), "at the start");
        assert_eq!(all(&format!("a{selector}{selector}")), format!("a{selector}{said}"), "a second one");
    }
}

#[test]
fn a_selector_after_a_character_that_shows_nothing_is_written_as_an_escape() {
    let said = escaped('\u{fe0f}');
    for before in [' ', '\u{a0}', '\u{3000}', '\u{200c}', '\u{200d}'] {
        assert_eq!(all(&format!("{before}\u{fe0f}")), format!("{before}{said}"), "U+{:04X}", u32::from(before));
    }
    for before in ['\n', '\u{200b}', '\u{2065}', '\u{3164}'] {
        let out = all(&format!("a{before}\u{fe0f}"));
        assert!(out.ends_with(&said), "U+{:04X}: {out:?}", u32::from(before));
    }
    let after_a_flag = format!("{}\u{fe0f}", FLAGS[0]);
    assert_eq!(all(&after_a_flag), format!("{}{said}", FLAGS[0]));
}

#[test]
fn a_run_of_a_hundred_selectors_keeps_the_first_only() {
    for selector in ['\u{180b}', '\u{fe00}', '\u{e01ef}'] {
        let run = selector.to_string().repeat(100);
        assert_eq!(all(&format!("a{run}")), format!("a{selector}{}", escaped(selector).repeat(99)));
    }
}

#[test]
fn an_escape_of_a_selector_is_kept_whole_or_dropped_whole() {
    assert_eq!(shown_chars("\u{fe0f}".chars(), 8), escaped('\u{fe0f}'));
    assert_eq!(shown_chars("\u{fe0f}".chars(), 7), "\u{2026}");
}

#[test]
fn in_json_a_selector_stays_only_after_a_character_of_the_value_and_reads_back_the_same() {
    // The value, and the JSON that a program is given for it: a quote that opens a string holds nothing, and `\n`, `\t` and `\u001b` stand for characters that show nothing.
    for (value, expected) in [
        ("\u{fe0f}x", r#""\ufe0fx""#),
        ("a\u{fe0f}\u{fe0f}", "\"a\u{fe0f}\\ufe0f\""),
        ("x\n\u{fe0f}", r#""x\n\ufe0f""#),
        ("x\t\u{fe0f}", r#""x\t\ufe0f""#),
        ("\u{1b}\u{fe0f}", r#""\u001b\ufe0f""#),
        ("\\n\u{fe0f}", "\"\\\\n\u{fe0f}\""),
        ("\"\u{fe0f}", "\"\\\"\u{fe0f}\""),
        ("a\u{e0100}\u{e0101}", "\"a\u{e0100}\\udb40\\udd01\""),
        ("\u{1f44d}\u{fe0f}", "\"\u{1f44d}\u{fe0f}\""),
    ] {
        let out = hidden_escaped(serde_json::to_string(value).expect("json"));
        assert_eq!(out, expected, "{value:?}");
        assert_eq!(serde_json::from_str::<String>(&out).expect("still json"), value);
    }
}

#[test]
fn a_selector_at_the_start_of_a_key_and_of_a_message_is_written_as_an_escape() {
    let out = hidden_escaped(serde_json::to_string(&serde_json::json!({ "\u{fe0f}k": 1 })).expect("json"));
    assert_eq!(out, r#"{"\ufe0fk":1}"#);
    assert_eq!(hidden_escaped("no page \u{fe0f}".to_owned()), "no page \\ufe0f");
}

#[test]
fn every_character_of_the_lists_in_json_is_written_as_an_escape_and_reads_back_the_same() {
    let name: String = std::iter::once('x').chain(hidden()).chain(selectors()).collect();
    let out = hidden_escaped(serde_json::to_string(&name).expect("json"));
    assert!(out.is_ascii(), "{out}");
    assert_eq!(serde_json::from_str::<String>(&out).expect("still json"), name);
}
