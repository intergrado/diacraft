use diacraft_report::{Picture, Run, TextKind};

use super::*;

#[test]
fn a_text_the_file_says_of_itself_loses_what_xml_cannot_hold() {
    assert_eq!(held("A\u{1}B\tC\nD"), Some("AB\tC\nD".to_owned()));
    for nothing in ["", "   ", "\u{0}\u{1f}", " \t\n"] {
        assert_eq!(held(nothing), None, "{nothing:?}");
    }
}

#[test]
fn the_file_says_the_title_and_the_first_line_under_it_as_its_author_and_no_date() {
    let mut report = Report::default();
    "Order".clone_into(&mut report.title);
    report.facts = vec![("Author".to_owned(), "Ana Lima".to_owned()), ("Other".to_owned(), "x".to_owned())];
    let made = metadata(&report);
    assert_eq!((made.title.as_deref(), made.authors.as_slice()), (Some("Order"), ["Ana Lima".to_owned()].as_slice()));
    assert_eq!((made.creator.as_str(), made.producer.as_str()), ("DiaCraft", "DiaCraft"));
    assert!(made.created.is_none() && made.modified.is_none());
    let empty = metadata(&Report::default());
    assert_eq!((empty.title, empty.authors.len()), (None, 0));
}

#[test]
fn a_slot_without_a_drawing_is_found_before_anything_is_written() {
    let mut report = Report::default();
    report.push(Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain("words")] }).unwrap();
    report.push(Block::Picture(Picture { slot: 1, alt: String::new(), caption: Vec::new(), width: 1.0, height: 1.0, wide: false })).unwrap();
    let one = [Drawing::picture(1, kurbo::Rect::new(0.0, 0.0, 1.0, 1.0), None)];
    assert_eq!(check_slots(&report, &one), Err(missing(1, 1)));
    let two = [one[0].clone(), one[0].clone()];
    assert_eq!(check_slots(&report, &two), Ok(()));
}

#[test]
fn a_layout_that_is_refused_keeps_its_words() {
    assert_eq!(refused(ProseError::Stopped), ExportError::Encode("the report was stopped".to_owned()));
    assert_eq!(
        refused(ProseError::TooManySheets { most: 5 }),
        ExportError::TooLarge("the report takes more than 5 sheets of paper; leave out some of its pages or elements".to_owned())
    );
    assert!(matches!(refused(ProseError::TooMuchText { most: 100 }), ExportError::TooLarge(_)));
}
