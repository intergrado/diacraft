//! The name and the state that the text of a data object says.

use super::parted;

/// The state is what a last line of its own has in square brackets. Brackets anywhere else are part of the name.
#[test]
fn the_state_is_a_last_line_in_brackets() {
    let cases = [
        ("Order\n[paid]", ("Order", Some("paid"))),
        ("Order\nof today\n[ paid in full ]", ("Order\nof today", Some("paid in full"))),
        ("[paid]", ("", Some("paid"))),
        ("Order\n[]", ("Order", Some(""))),
        ("Order\n[[paid]]", ("Order", Some("[paid]"))),
        ("Order [paid]", ("Order [paid]", None)),
        ("Order\n[paid] late", ("Order\n[paid] late", None)),
        ("[paid]\nOrder", ("[paid]\nOrder", None)),
        ("Order\n[", ("Order\n[", None)),
        ("Order\n[Größe 😀]", ("Order", Some("Größe 😀"))),
        ("", ("", None)),
    ];
    for (text, said) in cases {
        assert_eq!(parted(text), said, "{text:?}");
    }
}
