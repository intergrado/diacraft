use super::*;

fn at<'a>(name: &'a str, folder: &'a str) -> Named<'a> {
    Named { name, folder: Some(Path::new(folder)) }
}

fn unsaved(name: &str) -> Named<'_> {
    Named { name, folder: None }
}

#[test]
fn drawings_of_one_name_show_the_last_folder_that_differs() {
    let row = [at("plan.vsdx", "a/x"), at("plan.vsdx", "b/x"), at("plan.vsdx", "c")];
    assert_eq!(told_apart(&row), ["plan.vsdx (a)", "plan.vsdx (b)", "plan.vsdx (c)"]);
    let row = [at("plan.vsdx", "/home/jo/north"), at("plan.vsdx", "/home/jo/south")];
    assert_eq!(told_apart(&row), ["plan.vsdx (north)", "plan.vsdx (south)"]);
}

#[test]
fn names_that_differ_only_in_ascii_case_are_one_name() {
    let row = [at("Plan.vsdx", "north"), at("plan.vsdx", "south")];
    assert_eq!(told_apart(&row), ["Plan.vsdx (north)", "plan.vsdx (south)"]);
}

#[test]
fn folders_that_differ_only_in_ascii_case_are_one_folder() {
    let row = [at("plan.vsdx", "north"), at("plan.vsdx", "North"), at("plan.vsdx", "south")];
    assert_eq!(told_apart(&row), ["plan.vsdx", "plan.vsdx", "plan.vsdx (south)"]);
}

#[test]
fn a_name_alone_in_the_row_and_a_drawing_with_no_file_stay_as_they_are() {
    let row = [at("a.vsdx", "north"), unsaved("Drawing2"), unsaved("Drawing2")];
    assert_eq!(told_apart(&row), ["a.vsdx", "Drawing2", "Drawing2"]);
    let row = [unsaved("plan.vsdx"), at("plan.vsdx", "north")];
    assert_eq!(told_apart(&row), ["plan.vsdx", "plan.vsdx (north)"]);
    assert_eq!(told_apart(&[]), Vec::<String>::new());
}

#[test]
fn two_of_one_name_in_one_folder_stay_as_they_are() {
    assert_eq!(told_apart(&[at("plan.vsdx", "a/x"), at("plan.vsdx", "a/x")]), ["plan.vsdx", "plan.vsdx"]);
    let row = [at("plan.vsdx", "a/x"), at("plan.vsdx", "a/x"), at("plan.vsdx", "b/x")];
    assert_eq!(told_apart(&row), ["plan.vsdx", "plan.vsdx", "plan.vsdx (b)"]);
}

#[test]
fn a_folder_whose_whole_path_ends_another_path_leaves_the_name_bare() {
    let row = [at("plan.vsdx", "x"), at("plan.vsdx", "a/x")];
    assert_eq!(told_apart(&row), ["plan.vsdx", "plan.vsdx (a)"]);
}

#[test]
fn labels_that_would_be_alike_show_more_of_the_path() {
    let row = [at("plan.vsdx", "m/x"), at("plan.vsdx", "n/x"), at("plan.vsdx", "z/m")];
    assert_eq!(told_apart(&row), ["plan.vsdx (m/x)", "plan.vsdx (n)", "plan.vsdx (m)"]);
}

#[test]
fn folders_that_differ_only_after_the_cut_give_two_labels() {
    let row = [at("plan.vsdx", "Customer drawings of 2026 north"), at("plan.vsdx", "Customer drawings of 2026 south")];
    let labels = told_apart(&row);
    assert_ne!(labels[0], labels[1], "two drawings need two labels: {labels:?}");
    assert!(labels[0].contains("north") && !labels[0].contains("south"), "{labels:?}");
    assert!(labels[1].contains("south") && !labels[1].contains("north"), "{labels:?}");
}

#[test]
fn a_folder_name_of_ten_thousand_characters_is_cut() {
    let long = format!("home/{}", "n".repeat(10_000));
    let names = told_apart(&[at("plan.vsdx", &long), at("plan.vsdx", "home/south")]);
    assert_eq!(names[0], format!("plan.vsdx ({}\u{2026})", "n".repeat(24)));
    assert_eq!(names[1], "plan.vsdx (south)");
}

#[test]
fn control_characters_in_a_folder_name_reach_no_tab() {
    let names = told_apart(&[at("plan.vsdx", "a/n\u{1b}\n\u{202e}th"), at("plan.vsdx", "a/south")]);
    assert_eq!(names[0], "plan.vsdx (n\\u{1b}\\n\\u{202e}th)");
    assert!(names.iter().flat_map(|name| name.chars()).all(|ch| !ch.is_control() && ch != '\u{202e}'));
}
