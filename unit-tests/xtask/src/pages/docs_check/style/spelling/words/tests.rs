//! The list of British words: each kind of form, the capitals, and the words that only look alike.

use super::{DOUBLED, DOUBLED_ENDINGS, ISE, ISE_ENDINGS, PREFIXES, STEMS, WORDS, american};

#[test]
fn a_british_word_is_named_with_the_american_one_in_each_of_its_forms() {
    for (british, write) in [
        ("colour", "color"),
        ("colourful", "colorful"),
        ("recolours", "recolors"),
        ("greyed", "grayed"),
        ("centred", "centered"),
        ("centring", "centering"),
        ("licences", "licenses"),
        ("labelled", "labeled"),
        ("unlabelled", "unlabeled"),
        ("favourites", "favorites"),
        ("fibres", "fibers"),
        ("catalogued", "cataloged"),
        ("behaviour", "behavior"),
        ("neighbouring", "neighboring"),
        ("millimetres", "millimeters"),
        ("cancelled", "canceled"),
        ("modelling", "modeling"),
        ("travelled", "traveled"),
        ("dialogue", "dialog"),
        ("programmes", "programs"),
        ("practising", "practicing"),
        ("analysed", "analyzed"),
        ("minimise", "minimize"),
        ("organisations", "organizations"),
        ("customisable", "customizable"),
        ("unrecognised", "unrecognized"),
        ("synchronising", "synchronizing"),
    ] {
        assert_eq!(american(british).as_deref(), Some(write), "{british}");
    }
}

#[test]
fn the_american_word_has_the_capitals_of_the_british_one() {
    for (british, write) in [("Colours", "Colors"), ("GREY", "GRAY"), ("Third", ""), ("Licence", "License")] {
        assert_eq!(american(british).unwrap_or_default(), write, "{british}");
    }
}

#[test]
fn a_word_that_only_looks_british_passes() {
    for word in [
        "exercise",
        "exercises",
        "promise",
        "otherwise",
        "raise",
        "raised",
        "precise",
        "analysis",
        "analyses",
        "metric",
        "labelledby",
        "practice",
        "license",
        "licensed",
        "cancellation",
        "programmer",
        "parameter",
        "contour",
        "four",
        "hour",
        "your",
        "glamour",
        "advertise",
        "revise",
        "revised",
        "surprise",
        "enterprise",
        "clockwise",
        "noise",
        "filled",
        "controlled",
        "greyhound",
        "center",
        "color",
        "",
        "a",
    ] {
        assert_eq!(american(word), None, "{word}");
    }
}

/// No word the list asks for is itself refused, or a text could not be written at all.
#[test]
fn no_word_to_write_is_on_the_list() {
    let stems =
        STEMS.iter().flat_map(|(british, write, endings)| endings.iter().map(move |end| (format!("{british}{end}"), format!("{write}{end}"))));
    let doubled = DOUBLED.iter().flat_map(|verb| DOUBLED_ENDINGS.iter().map(move |end| (format!("{verb}l{end}"), format!("{verb}{end}"))));
    let ise = ISE.iter().flat_map(|verb| ISE_ENDINGS.iter().map(move |end| (format!("{verb}is{end}"), format!("{verb}iz{end}"))));
    let words = WORDS.iter().map(|(british, write)| ((*british).to_owned(), (*write).to_owned()));
    let mut seen = 0;
    for (british, write) in stems.chain(doubled).chain(ise).chain(words) {
        assert_eq!(american(&british).as_ref(), Some(&write), "{british}");
        assert_eq!(american(&write), None, "{write}, for {british}");
        seen += 1;
    }
    assert!(seen > 1_000, "{seen}");
    assert_eq!(PREFIXES.first(), Some(&""), "a word with nothing before it is looked up as it is, first");
}
