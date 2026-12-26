//! Which Shape Data rows an expression names of its own sheet.

use diacraft_formula::parse;

use super::{data_row, data_rows};

/// The names of the rows that `text` names, in the order of the alphabet.
fn named(text: &str) -> Vec<String> {
    let expr = parse(text).ast.unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let mut names: Vec<String> = data_rows(&expr).iter().filter_map(data_row).collect();
    names.sort_unstable();
    names
}

#[test]
fn a_row_is_named_wherever_it_stands_in_the_expression() {
    assert_eq!(named("Prop.Cost"), ["cost"]);
    assert_eq!(named("IF(TRUE,TRUE,Prop.A)&-Prop.B&Prop.C%"), ["a", "b", "c"]);
    assert_eq!(named("AND(Prop.A.Label=\"x\",OR(NOT(Prop.B),Width>Prop.C))"), ["a", "b", "c"]);
    assert_eq!(
        named("PARENTSHEET(Prop.A)!Width+PARENTSHEET(Prop.B)!NOT(Prop.C)"),
        ["a", "b", "c"],
        "the arguments of a call before a name are the sheet's own"
    );
}

#[test]
fn a_row_named_twice_or_in_another_letter_case_is_one_row() {
    assert_eq!(named("OR(Prop.Cost,Prop.COST,Prop.Cost.Label)"), ["cost"]);
}

#[test]
fn a_row_of_another_sheet_or_section_and_a_name_in_a_text_are_no_row_of_the_sheet() {
    for text in [
        "Sheet.5!Prop.Cost",
        "ThePage!Prop.Cost",
        "User.Cost",
        "Controls.Cost",
        "Width",
        "Actions.Cost.Checked",
        "FILTERSET(CALLOUTS(),\"Prop.Cost\")",
    ] {
        assert_eq!(named(text), Vec::<String>::new(), "{text}");
    }
}
