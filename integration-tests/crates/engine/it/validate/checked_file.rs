//! The validation part of a saved `.vsdx`, `.vsdm` and `.vstx` as the reference application takes it: after a check, for a file of another program, and for a file of an older DiaCraft.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::check_diagram::{flowchart, issues, open, package_with};
use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const PART: &str = "/visio/validation.xml"; // brand-ok: a part name the format defines

/// The text of the validation part of the file `name`.
fn part_of(dir: &Dir, name: &str) -> String {
    let pkg = diacraft_opc::Package::read(&dir.read(name), &diacraft_opc::Limits::default()).unwrap();
    String::from_utf8(pkg.part(PART).unwrap_or_else(|| panic!("{name} has no validation part")).to_vec()).unwrap()
}

/// Saves as `name`, and takes the check after the save, which names no difference, to say that the file holds what the drawing does.
fn saved_as(s: &mut Session, dir: &Dir, name: &str) -> String {
    let answer = run(s, "file.save_as", json!({"path": dir.path(name)}));
    assert_eq!(answer["checked"]["classes"], json!([]), "{name}: {answer}");
    part_of(dir, name)
}

/// Saves into the drawing's own file.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> String {
    let answer = run(s, "file.save", json!({}));
    assert_eq!(answer["checked"]["classes"], json!([]), "{name}: {answer}");
    part_of(dir, name)
}

fn properties(xml: &str) -> &str {
    let at = xml.find("<ValidationProperties").unwrap_or_else(|| panic!("there is no ValidationProperties: {xml}"));
    xml[at..].split_inclusive('>').next().unwrap_or_default()
}

/// A second save of a drawing that did not change writes the same file. The clock of `s` stands still, since a save says when it was made.
fn a_save_again_is_no_edit(s: &mut Session, dir: &Dir, name: &str) {
    let first = dir.read(name);
    run(s, "file.save", json!({}));
    assert!(dir.read(name) == first, "{name}: the second save wrote other bytes");
}

#[test]
fn a_checked_drawing_holds_show_ignored_and_a_time_with_no_zone_in_every_file_type() {
    for name in ["checked.vsdx", "checked.vsdm", "checked.vstx"] {
        let (mut s, _page, _ids) = flowchart();
        s.pin_clock(Some(1_900_000_000));
        run(&mut s, "process.check_diagram", json!({}));
        let dir = Dir::new();
        let xml = saved_as(&mut s, &dir, name);
        assert_eq!(properties(&xml), r#"<ValidationProperties LastValidated="2030-03-17T17:46:40" ShowIgnored="0"/>"#, "{name}");
        assert_eq!(xml.matches("<Issue ").count(), 3, "{name}: {xml}");
        // A template is not the file of the drawing it was saved from, and opens as a copy: there is nothing to save again into.
        if name.ends_with(".vstx") {
            continue;
        }
        a_save_again_is_no_edit(&mut s, &dir, name);
        // The file opened again, checked and saved is in the same form.
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap();
        back.pin_clock(Some(1_900_000_060));
        run(&mut back, "process.check_diagram", json!({}));
        let xml = saved(&mut back, &dir, name);
        assert_eq!(properties(&xml), r#"<ValidationProperties LastValidated="2030-03-17T17:47:40" ShowIgnored="0"/>"#, "{name}");
    }
}

#[test]
fn a_check_with_no_issue_writes_show_ignored_and_an_empty_list_of_issues() {
    let mut s = blank_session();
    s.pin_clock(Some(1_900_000_000));
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["issues"], 0, "{answer}");
    let dir = Dir::new();
    let xml = saved_as(&mut s, &dir, "empty.vsdx");
    assert!(properties(&xml).ends_with(r#" ShowIgnored="0"/>"#), "{xml}");
    assert!(xml.contains("<Issues/>"), "{xml}");
    a_save_again_is_no_edit(&mut s, &dir, "empty.vsdx");
}

#[test]
fn an_ignored_issue_an_ignored_rule_and_show_ignored_are_in_the_part() {
    let (mut s, _page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let list: Vec<Value> = issues(&mut s, true);
    let (first, second) = (list[0]["id"].as_u64().unwrap(), list[1]["id"].as_u64().unwrap());
    run(&mut s, "process.ignore_issue", json!({"issue": first}));
    run(&mut s, "process.ignore_rule", json!({"issue": second}));
    let dir = Dir::new();
    let xml = saved_as(&mut s, &dir, "ignored.vsdx");
    assert!(xml.contains(&format!(r#"<Issue ID="{first}" Ignored="1">"#)), "{xml}");
    assert_eq!(xml.matches(r#" Ignored="1">"#).count(), 2, "the issue and the rule: {xml}");
    assert!(properties(&xml).ends_with(r#" ShowIgnored="0"/>"#), "{xml}");
    run(&mut s, "process.show_ignored", json!({"on": true}));
    let xml = saved(&mut s, &dir, "ignored.vsdx");
    assert!(properties(&xml).ends_with(r#" ShowIgnored="1"/>"#), "{xml}");
    run(&mut s, "process.show_ignored", json!({"on": false}));
    let xml = saved(&mut s, &dir, "ignored.vsdx");
    assert!(properties(&xml).ends_with(r#" ShowIgnored="0"/>"#), "{xml}");
}

/// [`package_with`]'s file as another program writes it before any check: its rules, an empty list of issues and no `ValidationProperties`.
fn never_checked() -> Vec<u8> {
    package_with(|xml| {
        let xml = xml.replace(r#"<ValidationProperties ShowIgnored="0"/>"#, "");
        let (start, end) = (xml.find("<Issues>").unwrap(), xml.find("</Issues>").unwrap() + "</Issues>".len());
        format!("{}<Issues/>{}", &xml[..start], &xml[end..])
    })
}

#[test]
fn a_file_of_another_program_with_rules_and_no_issues_is_written_in_that_form_once_checked() {
    let dir = Dir::new();
    let mut s = open(&dir, "theirs.vsdx", &never_checked());
    run(&mut s, "process.check_diagram", json!({}));
    let xml = saved(&mut s, &dir, "theirs.vsdx");
    assert!(properties(&xml).starts_with("<ValidationProperties LastValidated=\""), "{xml}");
    assert!(properties(&xml).ends_with(r#" ShowIgnored="0"/>"#), "{xml}");
    assert!(xml.contains("<Issue ID="), "the check found some: {xml}");
}

#[test]
fn a_file_with_no_properties_element_keeps_its_part_byte_for_byte_until_it_is_checked() {
    let dir = Dir::new();
    let bytes = never_checked();
    let original = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap().part(PART).unwrap().to_vec();
    let mut s = open(&dir, "theirs.vsdx", &bytes);
    drop_shape(&mut s, "Rectangle", 4.0, 4.0);
    assert_eq!(saved(&mut s, &dir, "theirs.vsdx").into_bytes(), original);
}

#[test]
fn a_file_of_an_older_diacraft_is_written_right_at_its_next_save_with_no_edit() {
    let dir = Dir::new();
    let bytes = package_with(|xml| {
        xml.replace(r#"<ValidationProperties ShowIgnored="0"/>"#, r#"<ValidationProperties LastValidated="2026-12-24T17:29:58Z"/>"#)
    });
    let mut s = open(&dir, "old.vsdx", &bytes);
    s.pin_clock(Some(1_900_000_000));
    let xml = saved(&mut s, &dir, "old.vsdx");
    assert_eq!(properties(&xml), r#"<ValidationProperties LastValidated="2026-12-24T17:29:58" ShowIgnored="0"/>"#);
    a_save_again_is_no_edit(&mut s, &dir, "old.vsdx");
}
