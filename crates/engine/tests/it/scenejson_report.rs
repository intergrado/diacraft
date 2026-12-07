use diacraft_engine::{drawiofile, import};
use serde_json::json;
#[test]
fn existing_import_json_and_words_are_unchanged() {
    let v = json!({"name":"a.drawio","notes":[{"class":"drawio_effect_dropped","count":2,"cases":[]}],"routed":0,"left_unrouted":0});
    let dto = import::Imported::from_json(&v).unwrap();
    assert_eq!(dto.to_json(), v);
    assert_eq!(import::words(&dto), drawiofile::words(&dto));
    assert_eq!(import::what_changed(&dto), ["2 hand-drawn, glass or comic looks are drawn plain."]);
}
