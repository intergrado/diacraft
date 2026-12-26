//! The tests of the version a recovery copy holds: compared by the documents it names, in their order.

use std::sync::Arc;

use super::*;

fn of(documents: &[&Arc<Document>]) -> Version {
    documents.iter().map(|document| Arc::downgrade(document)).collect()
}

#[test]
fn a_version_is_its_documents_in_their_order() {
    let (one, two) = (Arc::new(Document::new_blank()), Arc::new(Document::new_blank()));
    assert!(of(&[&one, &two]).is(&of(&[&one, &two])));
    assert!(!of(&[&one, &two]).is(&of(&[&two, &one])), "the order counts");
    assert!(!of(&[&one, &two]).is(&of(&[&one])) && !of(&[&one]).is(&of(&[&one, &two])), "a window more or less is another version");
    assert!(Version::from(Arc::downgrade(&one)).is(&of(&[&one])));
    assert!(Version::default().is(&Version::default()) && !Version::default().is(&of(&[&one])));
}

/// A document that is gone is no other's: a new one in its place in memory is another version.
#[test]
fn a_version_keeps_no_document_and_is_not_taken_for_a_later_one() {
    let first = Arc::new(Document::new_blank());
    let version = of(&[&first]);
    assert_eq!(Arc::strong_count(&first), 1, "the version keeps nothing alive");
    drop(first);
    let next = Arc::new(Document::new_blank());
    assert!(!version.is(&of(&[&next])));
}
