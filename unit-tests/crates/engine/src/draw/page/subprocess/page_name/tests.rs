//! Unit tests of the name a page takes from the text a shape shows.

use diacraft_testkit::fixtures::blank_document;

use super::page_name as name;

#[test]
fn spp_v2_the_whole_text_gives_the_name_with_one_blank_for_line_ends_and_a_low_line_for_a_slash() {
    let doc = blank_document();
    for (shown, expected) in [
        ("Check\nthe order", "Check the order"),
        ("  Pick \t up ", "Pick up"),
        ("\n \t\nSecond", "Second"),
        ("\n\nPick", "Pick"),
        ("Line\u{2028}two", "Line two"),
        ("Para\u{2029}two", "Para two"),
        ("Return\rtwo", "Return two"),
        ("Pi\u{200b}ck\u{7}", "Pick"),
        ("\u{feff}\nSeen", "Seen"),
        ("Pick / pack", "Pick _ pack"),
        ("In/out", "In_out"),
    ] {
        assert_eq!(name(&doc, shown).as_deref(), Some(expected), "{shown:?}");
    }
}

#[test]
fn spp_v2_nothing_left_or_page_and_digits_takes_the_name_of_an_added_page() {
    let doc = blank_document();
    for shown in ["", "  \n\t\n", "\u{200b}", "page7", "PAGE12"] {
        assert_eq!(name(&doc, shown), None, "{shown:?}");
    }
}

#[test]
fn spp_v2_a_long_name_stays_whole_up_to_255_characters_and_is_cut_at_a_character_a_person_sees() {
    let doc = blank_document();
    assert_eq!(name(&doc, &"x".repeat(42)).unwrap(), "x".repeat(42));
    assert_eq!(name(&doc, &"x".repeat(300)).unwrap(), "x".repeat(255));
    assert_eq!(name(&doc, &format!("{}e\u{301}x", "x".repeat(254))).unwrap(), "x".repeat(254));
    assert_eq!(name(&doc, &format!("{} y", "x".repeat(254))).unwrap(), "x".repeat(254));
}

#[test]
fn spp_v2_a_taken_name_is_numbered_in_any_letter_case() {
    let mut doc = blank_document();
    assert_eq!(name(&doc, "pAGE-1").as_deref(), Some("pAGE-1-2"));
    doc.add_page(Some("Pay")).unwrap();
    doc.add_page(Some("pAy-2")).unwrap();
    assert_eq!(name(&doc, "pay").as_deref(), Some("pay-3"));
}

#[test]
fn spp_v2_the_number_fits_in_the_255_characters() {
    let base = "abcde".repeat(51);
    let mut doc = blank_document();
    doc.add_page(Some(&base)).unwrap();
    for n in 2..=9 {
        doc.add_page(Some(&format!("{}-{n}", &base[..253]))).unwrap();
    }
    assert_eq!(name(&doc, &base).unwrap(), format!("{}-10", &base[..252]));
}

#[test]
fn only_the_first_4096_characters_are_read() {
    let doc = blank_document();
    assert_eq!(name(&doc, &format!("{}Late", "\n".repeat(4_096))), None);
}
