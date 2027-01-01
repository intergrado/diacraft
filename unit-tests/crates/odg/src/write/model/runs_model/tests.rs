use super::*;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

fn text(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Default::default() }
}

#[test]
fn a_carriage_return_is_a_line_break_and_cr_lf_is_one() {
    let t = text(vec![chars("a\r\nb\rc\nd")]);
    let model = model_paragraphs(&t, &mut 0).unwrap();
    let shown: Vec<&str> = model.paras.iter().map(|p| p.chars.as_str()).collect();
    assert_eq!(shown, ["a", "b", "c", "d"]);
    assert!(model.carriage_returns);
    // A `CR LF` that two parts divide is one break too.
    let t = text(vec![chars("a\r"), chars("\nb")]);
    let model = model_paragraphs(&t, &mut 0).unwrap();
    let shown: Vec<&str> = model.paras.iter().map(|p| p.chars.as_str()).collect();
    assert_eq!(shown, ["a", "b"]);
    let t = text(vec![chars("a\n")]);
    assert!(!model_paragraphs(&t, &mut 0).unwrap().carriage_returns);
}

/// A line feed after a carriage return is the rest of its break when what lies between them has no character of its own: a part with none, or a field that is written as its characters.
#[test]
fn a_cr_lf_that_a_field_or_an_empty_part_divides_is_one_break() {
    for parts in [vec![chars("a\r"), chars(""), chars("\nb")], vec![chars("a\r"), TextPart::Fld { ix: 0, text: Arc::from("\nb") }]] {
        let t = text(parts.clone());
        let model = model_paragraphs(&t, &mut 0).unwrap();
        let shown: Vec<&str> = model.paras.iter().map(|p| p.chars.as_str()).collect();
        assert_eq!(shown, ["a", "b"], "{parts:?}");
    }
}

#[test]
fn a_row_holds_across_paragraphs_and_the_last_pp_before_a_paragraph_s_end_sets_it() {
    let t = text(vec![TextPart::Pp(1), chars("ab"), TextPart::Cp(2), chars("c\nd"), TextPart::Pp(3), chars("e")]);
    let model = model_paragraphs(&t, &mut 0).unwrap();
    type Seen = Vec<(u32, Vec<(usize, usize, u32)>)>;
    let rows: Seen = model.paras.iter().map(|p| (p.pp, p.stretches.iter().map(|s| (s.start, s.end, s.row)).collect())).collect();
    assert_eq!(rows, [(1, vec![(0, 2, 0), (2, 3, 2)]), (3, vec![(0, 2, 2)])]);
}

#[test]
fn a_field_is_an_inline_element_whose_characters_are_the_paragraph_s() {
    let t = text(vec![chars("a "), TextPart::Fld { ix: 4, text: Arc::from("12") }, chars(" b")]);
    let model = model_paragraphs(&t, &mut 0).unwrap();
    let para = &model.paras[0];
    assert_eq!(para.chars, "a 12 b");
    assert_eq!(para.count, 6);
    assert!(matches!(para.inlines.as_slice(), [Inline::Field { at: 2, len: 2, ix: 4, .. }]));
    assert_eq!(para.pieces.iter().map(|p| p.kind).collect::<Vec<_>>(), [PieceKind::Text, PieceKind::Field, PieceKind::Text]);
    // A shown text with a line break or a doubled space is not an element's content.
    for shown in ["a\nb", "a  b", " a", "a ", "", "a\tb"] {
        let t = text(vec![TextPart::Fld { ix: 0, text: Arc::from(shown) }]);
        let model = model_paragraphs(&t, &mut 0).unwrap();
        assert_eq!(model.fields_as_text, 1, "{shown:?}");
    }
}

#[test]
fn a_text_past_the_bound_or_with_a_character_xml_forbids_is_refused_in_words() {
    let t = text(vec![chars("a\u{1}b")]);
    assert_eq!(model_paragraphs(&t, &mut 0).unwrap_err(), super::super::super::splice::WORDS_XML_CHAR);
    let t = text(vec![TextPart::Chars(Arc::from("a".repeat(MOST_TEXT + 1)))]);
    assert_eq!(model_paragraphs(&t, &mut 0).unwrap_err(), WORDS_TEXT_SIZE);
}

#[test]
fn the_cursor_gives_the_script_type_of_each_stretch_in_one_walk() {
    // a b, three Japanese letters, c d, an Arabic letter: eight characters.
    let text = "ab\u{65E5}\u{672C}\u{8A9E}cd\u{0639}";
    let mut cursor = SlotCursor::new(text);
    assert_eq!(cursor.letters(0, 2).slot(), FontSlot::Latin);
    assert_eq!(cursor.letters(2, 5).slot(), FontSlot::Asian);
    assert_eq!(cursor.letters(5, 8).slot(), FontSlot::Latin, "two Latin letters and one Arabic one");
    assert_eq!(cursor.letters(7, 8).slot(), FontSlot::Complex);
    // In order, each character is walked about once: skipped to a stretch's start and counted in the stretch.
    assert!(cursor.walked() <= 3 * text.chars().count(), "{}", cursor.walked());
    // A stretch asked for out of order is the same answer, from a walk from the start.
    assert_eq!(cursor.letters(2, 5).slot(), FontSlot::Asian);
    assert_eq!(cursor.letters(0, 8).slot(), FontSlot::Latin);
    // A stretch past the end holds no letter, and a wide one is cut at the text's end.
    assert_eq!(cursor.letters(8, 100).slot(), FontSlot::Latin);
    assert_eq!(cursor.letters(100, 200).slot(), FontSlot::Latin);
    assert_eq!(cursor.letters(4, 3).slot(), FontSlot::Latin, "an empty stretch");
    assert_eq!(SlotCursor::new("").letters(0, 5).slot(), FontSlot::Latin);
}

/// The letters of a field are no part of the letters of a stretch: at the start, at the end, and where a field runs from one stretch into the next.
#[test]
fn the_cursor_leaves_the_letters_of_fields_out() {
    // A field of three Latin letters, two Hebrew ones, and a field of three Latin letters.
    let text = "abc\u{5D0}\u{5D1}def";
    let ends = [(0, 3), (7, 10)];
    let mut cursor = SlotCursor::new(text).leaving_out(&ends);
    assert_eq!(cursor.letters(0, 8).slot(), FontSlot::Complex);
    assert_eq!(cursor.letters(0, 3).slot(), FontSlot::Latin, "no letter but a field's, so none");
    assert_eq!(cursor.letters(3, 8).slot(), FontSlot::Complex);
    // Two Hebrew letters, a field of four Latin ones across two stretches, two Hebrew letters.
    let text = "\u{5D0}\u{5D1}abcd\u{5D2}\u{5D3}";
    let across = [(4, 8)];
    let mut cursor = SlotCursor::new(text).leaving_out(&across);
    assert_eq!(cursor.letters(0, 4).slot(), FontSlot::Complex);
    assert_eq!(cursor.letters(4, 8).slot(), FontSlot::Complex);
    assert_eq!(cursor.letters(0, 8).slot(), FontSlot::Complex, "asked again from the start");
    // Places that are not in the text, or out of order, take nothing out and read nothing outside it.
    let wild = [(100, 200), (3, 1), (0, usize::MAX)];
    let mut cursor = SlotCursor::new("ab").leaving_out(&wild);
    let _ = cursor.letters(0, 2).slot();
    let _ = cursor.letters(1, usize::MAX).slot();
}

#[test]
fn the_characters_stamp_is_the_one_the_reader_made_when_the_pieces_are_the_same() {
    let a = text(vec![chars("ab"), TextPart::Cp(1), chars("cd")]);
    let p = &model_paragraphs(&a, &mut 0).unwrap().paras[0];
    let same = characters_stamp(p, [(2u32, 4u32)].into_iter());
    assert_eq!(same, characters_stamp(p, [(2u32, 4u32)].into_iter()));
    assert_ne!(same, characters_stamp(p, [(2u32, 3u32)].into_iter()), "the places of the spans are in it");
    // The same characters on one row are one piece, on two rows two.
    let one = text(vec![chars("abcd")]);
    let q = &model_paragraphs(&one, &mut 0).unwrap().paras[0];
    assert_ne!(characters_stamp(q, std::iter::empty()), characters_stamp(p, std::iter::empty()));
}
