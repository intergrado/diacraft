use super::*;

#[test]
fn a_legal_name_stays_as_it_is() {
    let given = ["Run", "Elements", "a b", "it's", "Ω (min)", &"n".repeat(31)];
    let (names, changed) = mended(given);
    assert_eq!(names, given);
    assert_eq!(changed, 0);
}

#[test]
fn a_name_is_cut_at_31_utf16_units_and_no_pair_is_split() {
    let (names, changed) = mended(["a".repeat(32).as_str(), format!("{}\u{1f389}", "b".repeat(30)).as_str()]);
    assert_eq!(names, ["a".repeat(31), "b".repeat(30)]);
    assert_eq!(changed, 2);
}

#[test]
fn the_characters_a_name_may_not_hold_become_low_lines() {
    let (names, changed) = mended(["a:b\\c/d?e*f[g]h", "i\u{0}j\nk\u{fffe}l"]);
    assert_eq!(names, ["a_b_c_d_e_f_g_h", "i_j_k_l"]);
    assert_eq!(changed, 2);
}

#[test]
fn a_name_keeps_no_apostrophe_at_an_end() {
    let (names, _) = mended(["'quoted'", "'", &format!("{}'", "c".repeat(30)), &format!("{}'x", "d".repeat(30))]);
    assert_eq!(names, ["_quoted_".to_owned(), "_".to_owned(), format!("{}_", "c".repeat(30)), format!("{}_", "d".repeat(30))]);
}

#[test]
fn an_empty_name_is_told_by_its_place() {
    let (names, changed) = mended(["", "x", ""]);
    assert_eq!(names, ["Sheet1", "x", "Sheet3"]);
    assert_eq!(changed, 2);
}

#[test]
fn equal_names_without_regard_to_case_get_numbers() {
    let (names, changed) = mended(["a", "A", "a", "A 2"]);
    assert_eq!(names, ["a", "A 2", "a 3", "A 2 2"]);
    assert_eq!(changed, 3);
}

#[test]
fn a_long_equal_name_is_cut_to_make_room_for_its_number() {
    let long = "z".repeat(31);
    let (names, _) = mended([long.as_str(), long.as_str()]);
    assert_eq!(names, [long.clone(), format!("{} 2", "z".repeat(29))]);
}

#[test]
fn the_name_a_spreadsheet_keeps_for_itself_is_taken() {
    let (names, changed) = mended(["History", "history", "HISTORY"]);
    assert_eq!(names, ["History 2", "history 3", "HISTORY 4"]);
    assert_eq!(changed, 3);
}
