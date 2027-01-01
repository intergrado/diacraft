use crate::Session;
use crate::draw::protect::document_protection::DocumentProtection;
use diacraft_doc::Document;

fn protected() -> Session {
    let mut doc = Document::new_blank();
    DocumentProtection { styles: true, ..DocumentProtection::default() }.put(&mut doc);
    Session::with_test_document_on(crate::memory::Budget::private(), doc).unwrap()
}

#[test]
fn an_edit_outside_a_command_is_judged_at_once() {
    let mut s = protected();
    let error = s.edit("a root style renamed", |doc| {
        let root = doc.styles.get_mut(0).map(std::sync::Arc::make_mut).unwrap();
        root.name = Some("Other".into());
        Ok(())
    });
    assert!(error.unwrap_err().to_string().contains("Styles"));
    assert_eq!(s.document().unwrap().styles.iter().next().unwrap().name.as_deref(), Some("No Style"));
}

#[test]
fn a_command_leaves_no_watch_behind_it() {
    let mut s = protected();
    s.execute("page.add", &serde_json::json!({})).unwrap();
    assert!(s.state.as_ref().unwrap().watch.is_none());
}
