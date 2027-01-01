//! Which cells are the markup's own, and which widths keep words on one line.

use diacraft_doc::{Cell, Value};

use super::*;

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, Some(Value::from_text("1")))
}

#[test]
fn a_cell_is_the_markups_own_by_its_formula_and_not_by_its_value() {
    let given = Some("MAX(Width,TEXTWIDTH(TheText))");
    assert!(is_given(Some(&formula("MAX(Width,TEXTWIDTH(TheText))")), given));
    assert!(is_given(Some(&Cell::with_formula("MAX(Width,TEXTWIDTH(TheText))", Some(Value::from_text("7")))), given), "the value is this machine's");
    assert!(!is_given(Some(&formula("Width*1")), given));
    assert!(!is_given(Some(&Cell::inches(2.0)), given), "a width that a person set");
    assert!(!is_given(Some(&Cell::inherited(None)), given));
}

#[test]
fn a_missing_cell_is_the_markups_own_only_where_it_gives_none() {
    assert!(is_given(None, None));
    assert!(!is_given(None, Some("Width*0")));
    assert!(!is_given(Some(&formula("Width*0")), None));
}

#[test]
fn a_width_no_less_than_the_words_keeps_them_on_one_line() {
    for text in ["TEXTWIDTH(TheText)", "textwidth(thetext)", "MAX(Width,TEXTWIDTH(TheText))", "MAX(MAX(TEXTWIDTH(TheText),1),Width*2)"] {
        assert!(keeps_on_one_line(Some(&formula(text))), "{text}");
    }
}

#[test]
fn any_other_width_breaks_the_words() {
    let others = [
        "Width*1",
        "MIN(Width,TEXTWIDTH(TheText))",
        "TEXTWIDTH(TheText,Width)",
        "TEXTWIDTH(Sheet.5!TheText)",
        "TEXTWIDTH(TheText)*0.5",
        "MAX(Width,2)",
        "TEXTWIDTH(",
    ];
    for text in others {
        assert!(!keeps_on_one_line(Some(&formula(text))), "{text}");
    }
    assert!(!keeps_on_one_line(None));
    assert!(!keeps_on_one_line(Some(&Cell::inches(2.0))));
}

#[test]
fn a_width_of_very_many_maxima_is_looked_through_to_a_depth() {
    let deep = format!("{}TEXTWIDTH(TheText){}", "MAX(1,".repeat(MOST_DEPTH + 1), ")".repeat(MOST_DEPTH + 1));
    assert!(!keeps_on_one_line(Some(&formula(&deep))));
}

#[test]
fn a_block_that_the_styles_say_is_over_the_whole_frame() {
    let sheet = |cells: &[(&str, &str)]| {
        let mut sheet = Sheet::default();
        cells.iter().for_each(|(name, text)| sheet.cells.put(name, formula(text)));
        sheet
    };
    let words = "MAX(Width,TEXTWIDTH(TheText))";
    assert!(is_over_the_frame(&sheet(&[("TxtWidth", words), ("TxtPinX", "Width*0"), ("TxtLocPinX", "TxtWidth*0")])));
    assert!(is_over_the_frame(&sheet(&[("TxtWidth", "TEXTWIDTH(TheText)")])));
    assert!(!is_over_the_frame(&sheet(&[])), "no block");
    assert!(!is_over_the_frame(&sheet(&[("TxtWidth", "Width*1")])));
    assert!(!is_over_the_frame(&sheet(&[("TxtWidth", words), ("TxtPinX", "Width*0.25")])), "a place of its own");
    assert!(!is_over_the_frame(&sheet(&[("TxtWidth", words), ("TxtPinY", "Height*0")])), "a place up or down");
}
