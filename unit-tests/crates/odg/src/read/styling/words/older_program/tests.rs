//! Which generators are of a program whose files keep words on one line.

use super::*;

/// Whether the build id `id` of an OpenOffice.org keeps them.
fn kept(id: &str) -> bool {
    is_of_older_program(&format!("OpenOffice.org/3.2$Linux OpenOffice.org_project/{id}"))
}

#[test]
fn the_table_of_the_numbers_and_builds() {
    for (number, keeps) in [
        (0, false),
        (299, false),
        (300, true),
        (301, true),
        (330, true),
        (331, false),
        (340, false),
        (341, false),
        (350, false),
        (599, false),
        (600, true),
        (699, true),
        (700, false),
        (1000, false),
    ] {
        assert_eq!(kept(&format!("{number}m1$Build-9535")), keeps, "{number}");
    }
    assert!(kept("300m1$Build-9535") && !kept("300m1$Build-9536") && !kept("300m1$Build-99999999999999999999"));
    assert!(kept("301m1$Build-99999999999999999999"), "the build of another number is not looked at");
}

#[test]
fn a_number_past_every_limit_is_none_of_them() {
    assert!(!kept("99999999999999999999999m1$Build-1"));
}

#[test]
fn the_first_id_of_a_text_decides() {
    assert!(!is_of_older_program("a b/410m1$Build-1 c/320m1$Build-1"));
    assert!(is_of_older_program("a b/320m1$Build-1 c/410m1$Build-1"));
    // A slash that starts no id is passed over.
    assert!(is_of_older_program("a b/c/320m1$Build-1"));
}

#[test]
fn no_id_is_read_past_the_limit_or_in_a_text_with_no_blank() {
    let letters = "x".repeat(MOST_SCANNED);
    assert!(!is_of_older_program(&format!("a {letters}/320m1$Build-1")));
    assert!(!is_of_older_program("a/320m1$Build-1"));
    assert!(!is_of_older_program(""));
    assert!(!is_of_older_program("////////////////"));
    assert!(!is_of_older_program(" /"));
}

#[test]
fn diacraft_generators_below_point_three_point_one_prescribe_black_letters() {
    for generator in ["DiaCraft/0.2.8", "DiaCraft/0.3.0", "DiaCraft/0.3.0 with words behind it"] {
        assert!(is_of_diacraft_with_black_letters(generator), "{generator}");
    }
}

#[test]
fn diacraft_generators_need_three_numbers_below_the_cutoff() {
    for generator in [
        "DiaCraft/0.3.1",
        "DiaCraft/0.3.10",
        "DiaCraft/0.10.0",
        "DiaCraft/1.0.0",
        "DiaCraft/",
        "DiaCraft/x",
        "DiaCraft/0.3",
        "DiaCraft/0.3.0.0",
        "DrawingApp/0.3.0",
        "DiaCraft/18446744073709551616.3.0",
        "DiaCraft/0.18446744073709551616.0",
        "DiaCraft/0.2.18446744073709551616",
    ] {
        assert!(!is_of_diacraft_with_black_letters(generator), "{generator}");
    }
    let long = format!("DiaCraft/0.3.{}0", "0".repeat(MOST_SCANNED));
    assert!(!is_of_diacraft_with_black_letters(&long));
}
