use diacraft_doc::lang::parse;

use super::*;

fn of(text: &str) -> Quotes {
    Quotes::of(&parse(text).expect("a tag"))
}

#[test]
fn each_language_has_its_own_marks() {
    for (language, outer, inner) in [
        ("en-US", ('“', '”'), ('‘', '’')),
        ("de-DE", ('„', '“'), ('‚', '‘')),
        ("fr-FR", ('«', '»'), ('‘', '’')),
        ("fr-CH", ('«', '»'), ('‹', '›')),
        ("it-IT", ('«', '»'), ('‘', '’')),
        ("sv-SE", ('”', '”'), ('’', '’')),
    ] {
        let marks = of(language);
        assert_eq!((marks.pair(true), marks.pair(false)), (outer, inner), "{language}");
    }
}

#[test]
fn only_french_has_a_space_inside_the_outer_marks() {
    let french = of("fr-FR");
    assert_eq!((french.opening(true).as_str(), french.closing(true).as_str()), ("«\u{a0}", "\u{a0}»"));
    assert_eq!((french.opening(false).as_str(), french.closing(false).as_str()), ("‘", "’"));
    for language in ["en-US", "it-IT", "ru-RU"] {
        let marks = of(language);
        assert_eq!((marks.after_open, marks.before_close), (None, None), "{language}");
        assert_eq!(marks.opening(true).chars().count(), 1, "{language}");
    }
}
