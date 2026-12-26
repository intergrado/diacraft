//! The tests of what a snapshot for a recovery copy costs the thread that asks for it.

use diacraft_doc::Master;

use super::*;

/// A session with a drawing and a stencil `file-1` of `masters` masters that is open for editing and has changes.
fn session_with_a_large_stencil(masters: u32) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    let mut doc = Document::new_blank();
    for id in 1..=masters {
        doc.add_master(Master { id, name: Some(Arc::from(format!("Master {id}"))), ..Master::default() }).unwrap();
    }
    let mut state = State::fresh(Arc::new(doc));
    state.be_unsaved();
    s.add_editable("test", state, None).unwrap();
    s
}

/// The snapshot shares the document, whatever it holds: no master is read or copied before the worker has it.
#[test]
fn a_snapshot_of_a_large_stencil_copies_nothing() {
    let s = session_with_a_large_stencil(5_000);
    let doc = s.document_of(&DocId::Stencil("file-1".to_owned())).unwrap();
    let (held, masters) = (Arc::strong_count(&doc), doc.masters.get(0).map(Arc::strong_count));
    let captures = s.recovery_captures();
    assert_eq!(captures.len(), 1);
    assert!(Arc::ptr_eq(&captures[0].doc, &doc), "the snapshot is the session's document");
    assert_eq!(Arc::strong_count(&doc), held + 1, "one more hold of it and no copy");
    assert_eq!(doc.masters.get(0).map(Arc::strong_count), masters, "no list of masters was made");
}

/// With a master window that has changes the snapshot still copies nothing: the worker makes the copy with the new master, and the session's document stays as it was.
#[test]
fn the_worker_puts_a_windows_changes_in_and_not_the_snapshot() {
    let mut s = session_with_a_large_stencil(5_000);
    let id = DocId::Stencil("file-1".to_owned());
    s.execute("master.edit", &json!({"stencil": "file-1", "master": 7})).unwrap();
    s.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 1, "y": 1})).unwrap();
    let doc = s.document_of(&id).unwrap();
    let mut captures = s.recovery_captures();
    let capture = &mut captures[0];
    assert!(Arc::ptr_eq(&capture.doc, &doc) && capture.windows.len() == 1);
    assert_eq!(capture.take_in_windows(), ["Master 7 (recovered)"]);
    assert_eq!((capture.doc.masters.len(), doc.masters.len()), (5_001, 5_000));
    assert!(Arc::ptr_eq(&s.document_of(&id).unwrap(), &doc), "the session's document is the one it was");
}
