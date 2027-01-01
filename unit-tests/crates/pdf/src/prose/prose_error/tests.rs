use super::*;

#[test]
fn each_end_says_what_was_too_much_and_what_to_do() {
    let said = |error: ProseError| error.to_string();
    assert_eq!(said(ProseError::TooManySheets { most: 5 }), "the report takes more than 5 sheets of paper; leave out some of its pages or elements");
    assert_eq!(
        said(ProseError::TooMuchText { most: 16 * 1024 * 1024 }),
        "the report holds more than 16 MiB of text; leave out some of its pages or elements"
    );
    assert_eq!(said(ProseError::TooMuchText { most: 100 }), "the report holds more than 100 bytes of text; leave out some of its pages or elements");
    assert_eq!(said(ProseError::Stopped), "the report was stopped");
}
