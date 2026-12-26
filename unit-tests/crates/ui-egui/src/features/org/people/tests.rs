use serde_json::json;

use super::{exported_words, import_refusal, with_type};

#[test]
fn the_status_bar_counts_one_person_and_many() {
    assert_eq!(exported_words("Team.csv", 1), "Exported Team.csv: 1 person.");
    assert_eq!(exported_words("Team.csv", 41), "Exported Team.csv: 41 people.");
}

#[test]
fn more_people_than_import_takes_are_said() {
    let notes = json!(["The file holds 513 people: an import takes at most 512."]);
    assert_eq!(import_refusal(513, &notes), "Import takes at most 512 people.");
    assert_eq!(import_refusal(512, &json!([])), "");
}

#[test]
fn what_else_import_would_refuse_is_said_in_the_commands_words() {
    let roots = "65 people have no manager: an import takes at most 64.";
    let loops = "2 people are in a loop of reporting lines, or under one: an import cannot place them.";
    assert_eq!(import_refusal(65, &json!([roots])), roots);
    assert_eq!(import_refusal(3, &json!([loops])), loops);
}

#[test]
fn a_note_that_does_not_stop_an_import_is_not_said() {
    let notes = json!([
        "1 field was given a quote, so that a spreadsheet shows the text and does not run it: an import takes it off.",
        "An import takes at most 32 columns of data: 3 later columns of the file are not in `mapping`.",
        "2 hidden Shape Data fields were left out.",
    ]);
    assert_eq!(import_refusal(3, &notes), "");
}

#[test]
fn a_name_with_no_type_gets_xlsx_and_another_type_stays() {
    assert_eq!(with_type(std::path::Path::new("a/Team")), std::path::Path::new("a/Team.xlsx"));
    assert_eq!(with_type(std::path::Path::new("a/Team.txt")), std::path::Path::new("a/Team.txt"));
}
