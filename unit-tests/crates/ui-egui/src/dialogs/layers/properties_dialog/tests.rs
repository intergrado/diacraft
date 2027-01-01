use diacraft_engine::Session;
use diacraft_engine::draw::layers::page_layers;
use serde_json::json;

use super::PropertiesDialog;

fn names(s: &mut Session) -> Vec<String> {
    s.execute("layer.list", &json!({})).unwrap()["layers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|layer| layer["name"].as_str().unwrap().to_owned())
        .collect()
}

fn dialog_of(s: &Session) -> PropertiesDialog {
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap().id;
    let layers = page_layers(doc, page).unwrap();
    PropertiesDialog::new(page, &layers)
}

fn with_layers(names: &[&str]) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    for name in names {
        s.execute("layer.add", &json!({"name": name})).unwrap();
    }
    s
}

#[test]
fn a_plain_rename_is_sent_as_one_entry() {
    let mut s = with_layers(&["A", "B"]);
    let mut dialog = dialog_of(&s);
    dialog.rows[0].name = "C".to_owned();
    let changes = dialog.changes().unwrap();
    let set = changes["set"].as_array().unwrap();
    assert_eq!(set.len(), 1, "{changes}");
    assert_eq!((set[0]["layer"].as_str(), set[0]["name"].as_str()), (Some("A"), Some("C")), "{changes}");
    let applied = s.execute("layer.apply", &changes);
    assert!(applied.is_ok(), "a plain rename applies: {:?}", applied.err());
    assert_eq!(names(&mut s), ["C", "B"]);
}

#[test]
fn a_chain_of_three_renames_applies() {
    let mut s = with_layers(&["A", "B", "C"]);
    let mut dialog = dialog_of(&s);
    dialog.rows[0].name = "B".to_owned();
    dialog.rows[1].name = "C".to_owned();
    dialog.rows[2].name = "D".to_owned();
    let changes = dialog.changes().unwrap();
    let applied = s.execute("layer.apply", &changes);
    assert!(applied.is_ok(), "a chain of renames applies: {:?}", applied.err());
    assert_eq!(names(&mut s), ["B", "C", "D"]);
}

#[test]
fn an_exchange_of_two_names_applies() {
    let mut s = with_layers(&["A", "B"]);
    let mut dialog = dialog_of(&s);
    let first = dialog.rows[0].name.clone();
    dialog.rows[0].name = dialog.rows[1].name.clone();
    dialog.rows[1].name = first;
    let changes = dialog.changes().unwrap();
    let applied = s.execute("layer.apply", &changes);
    assert!(applied.is_ok(), "exchanged names apply: {:?}", applied.err());
    assert_eq!(names(&mut s), ["B", "A"]);
}
