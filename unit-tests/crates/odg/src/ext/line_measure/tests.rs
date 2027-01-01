use super::*;

/// The root of a document file with the attribute as `said`, and a child when `full`.
fn root(said: Option<&str>, full: bool) -> El {
    let child = El { name: "diacraft:words".to_owned(), attrs: Vec::new(), children: Vec::new() };
    El {
        name: "diacraft:document".to_owned(),
        attrs: [Some(("version", "2")), said.map(|word| ("line-height", word))]
            .into_iter()
            .flatten()
            .map(|(name, word)| (name.to_owned(), word.to_owned()))
            .collect(),
        children: if full { vec![Node::El(child)] } else { Vec::new() },
    }
}

/// What the attribute says on the root that a save writes, `None` where it writes no document file.
fn written(said: Option<&str>, full: bool, measure: LineMeasure) -> Option<Option<String>> {
    said_on(root(said, full), measure).map(|root| root.attr("line-height").map(str::to_owned))
}

#[test]
fn a_drawing_is_measured_by_the_font_without_a_document_file_or_where_the_file_says_so() {
    assert_eq!(of(false, None), LineMeasure::Font);
    assert_eq!(of(true, Some(&root(Some("font"), true))), LineMeasure::Font);
    for said in [None, Some("size"), Some(""), Some("Font"), Some(" font")] {
        assert_eq!(of(true, Some(&root(said, true))), LineMeasure::Size, "{said:?}");
    }
    // One that cannot be read says nothing.
    assert_eq!(of(true, None), LineMeasure::Size);
}

#[test]
fn the_attribute_goes_with_a_document_file_and_makes_none() {
    assert_eq!(written(None, true, LineMeasure::Font), Some(Some("font".to_owned())));
    assert_eq!(written(Some("font"), true, LineMeasure::Font), Some(Some("font".to_owned())));
    assert_eq!(written(Some("font"), false, LineMeasure::Font), None);
}

#[test]
fn a_drawing_measured_by_the_size_keeps_a_document_file_that_says_nothing_of_it() {
    assert_eq!(written(None, false, LineMeasure::Size), Some(None));
    assert_eq!(written(Some("font"), true, LineMeasure::Size), Some(None));
}

#[test]
fn a_word_of_another_build_stays_where_the_drawing_is_measured_by_the_size() {
    assert_eq!(written(Some("page"), true, LineMeasure::Size), Some(Some("page".to_owned())));
    assert_eq!(written(Some("page"), true, LineMeasure::Font), Some(Some("font".to_owned())));
}
