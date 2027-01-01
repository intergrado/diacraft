use super::*;
use diacraft_container::xml::parse;

fn cell(xml: &str) -> El {
    parse(xml.as_bytes()).unwrap()
}

fn read(xml: &str) -> Option<String> {
    let el = cell(xml);
    value(&el, el.local()).map(Cow::into_owned)
}

/// White space is kept in strings and means nothing in numbers, and an empty element is a value only in a string cell.
#[test]
fn a_value_is_the_text_of_its_element_by_the_kind_of_its_unit() {
    assert_eq!(read("<X> 3 </X>").as_deref(), Some("3"));
    assert_eq!(read("<X>\n\t-1.5e-3\r\n</X>").as_deref(), Some("-1.5e-3"));
    assert_eq!(read("<A Unit='STR'> a </A>").as_deref(), Some(" a "));
    assert_eq!(read("<A Unit='STR'> 3 </A>").as_deref(), Some(" 3 "));
    assert_eq!(read("<A> a </A>").as_deref(), Some(" a "), "text that is no number is as written");
    assert_eq!(read("<A> inf </A>").as_deref(), Some(" inf "), "a word is no number");
    assert_eq!(read("<Prompt> 3 </Prompt>").as_deref(), Some(" 3 "), "a string by its default unit");
    assert_eq!(read("<Prompt Unit='NUM'> 3 </Prompt>").as_deref(), Some("3"), "the unit written wins");
    assert_eq!(read("<Prompt/>").as_deref(), Some(""));
    assert_eq!(read("<Value Unit='STR'/>").as_deref(), Some(""));
    for none in ["<Value/>", "<X>  </X>", "<Prompt V='null'/>", "<Value Unit='STR' V='null'/>"] {
        assert_eq!(read(none), None, "{none}");
    }
    assert_eq!(read("<X>1<!-- c -->2</X>").as_deref(), Some("12"), "a comment is no part of a value");
}

/// An inherited string cell that holds no text has no value: it stands for what its master holds.
#[test]
fn an_inherited_string_cell_with_no_text_has_no_value() {
    assert_eq!(read("<Value Unit='STR' F='Inh'/>"), None);
    assert_eq!(read("<Value Unit='STR'/>").as_deref(), Some(""));
    assert_eq!(read("<Value Unit='STR' F='Inh'>abc</Value>").as_deref(), Some("abc"));
    assert_eq!(read("<Prompt F='Inh'/>"), None);
}

/// The control characters of the old format are read before a value is compared or judged.
#[test]
fn control_characters_of_the_old_format_are_read_before_a_value_is_compared_or_judged() {
    assert_eq!(read("<A Unit='STR'>a&#xE00A;b</A>").as_deref(), Some("a\nb"));
    assert_eq!(read("<Value Unit='STR'>&#xE000;</Value>").as_deref(), Some(""));
    assert_eq!(read("<X>&#xE000;</X>").as_deref(), Some(""));
    let same = |a: &str, b: &str| same_value(&cell(a), &cell(b), "X");
    assert!(same("<X>a&#xE00A;b</X>", "<X>a\nb</X>"));
    assert!(says_nothing(&cell("<RTLText Unit='STR'>&#xE000;</RTLText>"), "RTLText"));
}

/// A cell whose whole text is U+E000 alone holds the empty text, whatever its name and unit, unless it is inherited or null.
#[test]
fn a_lone_empty_control_character_is_the_empty_text() {
    assert_eq!(read("<Value>&#xE000;</Value>").as_deref(), Some(""));
    assert_eq!(read("<Format>&#xE000;</Format>").as_deref(), Some(""));
    assert_eq!(read("<X>&#xE000;</X>").as_deref(), Some(""));
    assert_eq!(read("<X Unit='NUM'>&#xE000;</X>").as_deref(), Some(""));
    assert_eq!(read("<Value V='null'>&#xE000;</Value>"), None);
    assert_eq!(read("<Value F='Inh'>&#xE000;</Value>"), None);
    assert_eq!(read("<Value/>"), None);
    let same = |a: &str, b: &str| same_value(&cell(a), &cell(b), "X");
    assert!(same("<X>&#xE000;</X>", "<X Unit='STR'></X>"));
    assert!(says_nothing(&cell("<X>&#xE000;</X>"), "X"));
    assert!(says_nothing(&cell("<RTLText>&#xE000;</RTLText>"), "RTLText"));
}

#[test]
fn two_values_are_one_as_numbers_where_both_are_and_as_text_otherwise() {
    let same = |a: &str, b: &str| same_value(&cell(a), &cell(b), "X");
    assert!(same("<X>2</X>", "<X> 2.0 </X>"));
    assert!(!same("<X>2</X>", "<X>3</X>"));
    assert!(same("<X>#102030</X>", "<X>#102030</X>"));
    assert!(!same("<X>2</X>", "<X>#102030</X>"));
    assert!(same("<X/>", "<X/>"));
    assert!(!same("<X/>", "<X>0</X>"));
}

#[test]
fn an_index_is_a_whole_number_with_no_sign() {
    assert_eq!(whole(" 7\n"), Some(7));
    assert_eq!(whole("4294967295"), Some(u32::MAX));
    for text in ["", "-1", "+1", "4294967296", "1.0", "x"] {
        assert_eq!(whole(text), None, "{text:?}");
    }
    assert_eq!(colour_index("LineColor", "2"), Some(2));
    assert_eq!(colour_index(COUNTS_FROM_ONE, "3"), Some(2));
    assert_eq!(colour_index(COUNTS_FROM_ONE, "0"), None, "no colour");
}

/// A cell says nothing when it holds no value, or the number 0 in any of its spellings.
#[test]
fn a_cell_says_nothing_when_it_holds_no_value_or_the_number_0() {
    let says = |xml: &str| says_nothing(&cell(xml), "RTLText");
    for nothing in [
        "<RTLText>0</RTLText>",
        "<RTLText> 0 </RTLText>",
        "<RTLText>0.0</RTLText>",
        "<RTLText>-0</RTLText>",
        "<RTLText/>",
        "<RTLText>  </RTLText>",
        "<RTLText F='1'>0</RTLText>",
        "<RTLText V='null'/>",
        "<RTLText Unit='STR'></RTLText>",
    ] {
        assert!(says(nothing), "{nothing}");
    }
    for something in ["<RTLText>1</RTLText>", "<RTLText>0.5</RTLText>", "<RTLText>x</RTLText>", "<RTLText>1e-9</RTLText>"] {
        assert!(!says(something), "{something}");
    }
}
