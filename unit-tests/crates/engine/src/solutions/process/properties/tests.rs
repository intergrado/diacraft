//! The limits and the line ends of one value of a process's rows.

use super::*;

const DESCRIPTION: &Row = &ROWS[0];
const VERSION: &Row = &ROWS[1];
const AUTHOR: &Row = &ROWS[2];

fn words(row: &Row, text: &str) -> String {
    checked(row, text).unwrap_err().message
}

#[test]
fn the_rows_are_the_three_of_the_table_in_its_order() {
    assert_eq!(rows(), [("BpmnDocumentation", "Description"), ("BpmnVersion", "Version"), ("BpmnAuthor", "Author")]);
}

#[test]
fn a_description_holds_32768_characters_and_one_line_rows_hold_255() {
    for (row, most) in [(DESCRIPTION, 32_768), (VERSION, 255), (AUTHOR, 255)] {
        // A letter of two bytes counts once.
        let most_text = "é".repeat(most);
        assert_eq!(checked(row, &most_text).unwrap(), most_text);
        assert!(words(row, &format!("{most_text}é")).contains(&format!("at most {most} characters")), "{}", row.label);
    }
}

#[test]
fn every_line_end_of_a_description_is_one_line_feed() {
    let typed = "one\r\ntwo\rthree\u{85}four\u{2028}five\u{2029}six\nseven\teight";
    assert_eq!(checked(DESCRIPTION, typed).unwrap(), "one\ntwo\nthree\nfour\nfive\nsix\nseven\teight");
}

#[test]
fn a_version_and_an_author_take_no_line_end() {
    for row in [VERSION, AUTHOR] {
        for end in ["\n", "\r\n", "\r", "\u{2028}", "\u{2029}", "\u{85}"] {
            let refused = words(row, &format!("1{end}2"));
            assert!(refused.contains(&format!("{} is one line", row.label)), "{refused}");
        }
    }
}

#[test]
fn a_control_character_is_refused_in_every_row_and_a_tab_only_in_a_row_of_one_line() {
    for row in [DESCRIPTION, VERSION, AUTHOR] {
        assert!(words(row, "a\u{7}b").contains("control characters"), "{}", row.label);
    }
    assert!(words(VERSION, "a\tb").contains("control characters"));
    assert_eq!(checked(DESCRIPTION, "a\tb").unwrap(), "a\tb");
}

#[test]
fn an_empty_value_is_taken() {
    for row in [DESCRIPTION, VERSION, AUTHOR] {
        assert_eq!(checked(row, "").unwrap(), "");
    }
}
