use std::sync::Arc;

use super::*;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// The parts of `Cp(1)`, a stretch and `Cp(0)` as nodes and read back.
fn read_back(stretch: Node) -> Vec<TextPart> {
    let (Node::Text(said) | Node::CData(said)) = &stretch else { return Vec::new() };
    drawn(vec![TextPart::Cp(1), chars(said), TextPart::Cp(0)], &[stretch])
}

#[test]
fn blanks_before_a_line_end_are_the_end_of_a_paragraph() {
    for (said, blanks, after) in [(" \n", " ", "\n"), ("  \t\n", "  \t", "\n"), ("\t \n\n", "\t ", "\n\n")] {
        let want = [TextPart::Cp(1), chars(blanks), TextPart::Cp(1), chars(after), TextPart::Cp(0)];
        assert_eq!(read_back(Node::Text(said.to_owned())), want, "{said:?}");
    }
}

#[test]
fn a_stretch_that_starts_with_the_line_end_and_one_in_a_cdata_section_are_indentation() {
    for stretch in [Node::Text("\n    ".to_owned()), Node::Text("\n \n".to_owned()), Node::CData(" \n".to_owned()), Node::CData(" \n    ".to_owned())]
    {
        let (Node::Text(said) | Node::CData(said)) = &stretch else { continue };
        let want = [TextPart::Cp(1), chars(said), TextPart::Cp(0)];
        assert_eq!(read_back(stretch), want);
    }
}

#[test]
fn every_stretch_is_read_back_as_it_was_carried() {
    for said in ["one", " ", "\n", " \n", "\n ", " \n ", "\t\n", "\t \n", "one \n", ""] {
        let read = read_back(node_of(said));
        assert_eq!(read, [TextPart::Cp(1), chars(said), TextPart::Cp(0)], "{said:?}");
    }
}
