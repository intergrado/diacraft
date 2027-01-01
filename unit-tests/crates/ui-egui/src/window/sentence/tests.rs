use super::*;

/// The first letter goes up and the rest stays as it is, whatever alphabet it is in; nothing is made of nothing.
#[test]
fn the_first_letter_goes_up_and_no_full_stop_is_added() {
    assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
    assert_eq!(capitalised("éclair AbC"), "Éclair AbC");
    assert_eq!(capitalised("ß"), "SS");
    assert_eq!(capitalised("  blanks"), "  blanks");
    assert_eq!(capitalised(""), "");
}

/// A sentence has its blanks taken off, its first letter up and one full stop, which is not added to words that end with one.
#[test]
fn a_sentence_is_trimmed_capitalised_and_ends_with_one_full_stop() {
    assert_eq!(sentence("the margins leave no room"), "The margins leave no room.");
    assert_eq!(sentence("  already said.  "), "Already said.");
    assert_eq!(sentence("Done."), "Done.");
    assert_eq!(sentence(""), ".");
}

#[test]
fn a_sentence_that_ends_with_a_mark_of_any_script_gets_no_other() {
    for said in ["Fertig!", "Weiter?", "Eines davon:", "Warten\u{2026}", "已完成。", "完了！", "続けますか？"] {
        assert_eq!(ended(said.to_owned()), said);
    }
}

#[test]
fn a_sentence_of_chinese_or_japanese_ends_with_their_own_full_stop() {
    assert_eq!(sentence("页面没有形状"), "页面没有形状。");
    assert_eq!(sentence("ページに図形がありません"), "ページに図形がありません。");
    assert_eq!(sentence("形状 Pump 3"), "形状 Pump 3.", "the end decides");
}

/// A note of several reasons that has no row as a whole is looked up part by part, and a note with a part that has no row stays in English whole.
#[test]
fn a_note_of_several_reasons_is_looked_up_part_by_part() {
    let catalogs = diacraft_i18n::install(diacraft_i18n::Catalogs::from_owned("de", "@msg\tshape {id} went away\tShape {id} ist weg\n"));
    diacraft_i18n::set_language(catalogs.lang("de").unwrap());
    assert_eq!(reason_joined("shape 4 went away; shape 5 went away", "; "), "Shape 4 ist weg; Shape 5 ist weg");
    let in_part = "shape 4 went away; shape 5 went away; no row of this";
    assert_eq!(reason_joined(in_part, "; "), in_part);
    // A note of more parts than are looked up, and one longer than is looked up, stay as they are.
    let many = vec!["shape 4 went away"; MOST_PARTS + 1].join("; ");
    assert_eq!(reason_joined(&many, "; "), many);
    let long = format!("shape 4 went away; {}", "x".repeat(MOST_JOINED_BYTES));
    assert_eq!(reason_joined(&long, "; "), long);
    let few = vec!["shape 4 went away"; MOST_PARTS].join("; ");
    assert_eq!(reason_joined(&few, "; "), vec!["Shape 4 ist weg"; MOST_PARTS].join("; "));
}
