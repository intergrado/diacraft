use super::*;

fn held() -> Fields {
    Fields { name: "Box".to_owned(), prompt: String::new(), keywords: String::new(), icon_size: 0, align: 0, match_by_name: false }
}

#[test]
fn a_zero_shows_as_the_first_choice_and_is_not_written() {
    let dialog = MasterDialog::new("file-1", Some("1".to_owned()), held());
    assert_eq!((dialog.now.icon_size, dialog.now.align), (1, 2), "Normal and Center");
    assert!(dialog.changed().is_empty(), "nothing was changed: {:?}", dialog.changed());
}

#[test]
fn only_what_differs_is_written_and_an_empty_name_is_no_name() {
    let mut dialog = MasterDialog::new("file-1", Some("1".to_owned()), held());
    dialog.now.name = "  ".to_owned();
    dialog.now.prompt = "Step".to_owned();
    dialog.now.align = 3;
    let changed = dialog.changed();
    let mut keys: Vec<&str> = changed.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["align_name", "prompt"]);
    assert_eq!(changed["align_name"], 3);
}

#[test]
fn a_new_name_is_written_without_its_outer_spaces() {
    let mut dialog = MasterDialog::new("file-1", None, Fields::default());
    dialog.now.name = " Crate ".to_owned();
    assert_eq!(dialog.changed()["name"], "Crate");
}
