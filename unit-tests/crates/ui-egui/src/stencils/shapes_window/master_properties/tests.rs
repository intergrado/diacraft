use super::*;

use diacraft_engine::Session;
use diacraft_engine::doc::RawAttrs;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder};

#[test]
fn master_properties_opens_the_master_with_the_id_before_a_master_named_by_that_number() {
    let doc =
        DocBuilder::new().master(2, MasterBuilder::new().name("7")).master(7, MasterBuilder::new().name("Box")).page(1, PageBuilder::new()).build();
    let session = Session::with_test_document(doc).unwrap();
    let mut app = DiacraftApp::new(session, None);
    app.execute("window.masterProperties", &json!({"stencil": "document", "master": 7})).unwrap();
    let shown = app.master_dialog_state();
    assert_eq!(shown["name"], json!("Box"), "{shown}");
    assert_eq!(shown["master"], json!("7"), "{shown}");
}

#[test]
fn match_by_name_is_ticked_for_true_as_the_engine_reads_it() {
    let yes = Master { raw: RawAttrs::from_pairs([("MatchByName", "true")]), ..Master::default() };
    assert!(fields_of(&yes).match_by_name, "MatchByName true is ticked");
    let one = Master { raw: RawAttrs::from_pairs([("MatchByName", "1")]), ..Master::default() };
    assert!(fields_of(&one).match_by_name, "MatchByName 1 is ticked");
}
