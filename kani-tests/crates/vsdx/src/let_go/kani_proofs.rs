//! Kani proofs of which relationships of a page or master a save lets go ([`was_let_go`]).
//!
//! What names a relationship is proved beside `diacraft_doc::package::LeadNames`. **Not proved here:** which parts go with the relationships, a walk of a graph of names in hash maps
//! (`docs/proofs.md`, "A walk of a graph on an explicit stack").

use super::was_let_go;

/// A relationship that anything names stays, whatever was noted. One that nothing names goes when a shape named it as the drawing was read, and with its page or master; one that no shape ever named,
/// on a page that is there, is the file's own and stays.
#[kani::proof]
fn a_relationship_goes_only_when_nothing_names_it_and_a_person_deleted_what_did() {
    let (named, noted, page_there): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let gone = was_let_go(named, noted, page_there);
    if named {
        assert!(!gone);
    }
    if !named && noted {
        assert!(gone);
    }
    if !named && !page_there {
        assert!(gone);
    }
    if !noted && page_there {
        assert!(!gone);
    }
    kani::cover!(gone & page_there, "a deleted shape");
    kani::cover!(gone & !page_there & !noted, "a deleted page, with what no shape of it named");
    kani::cover!(!gone & !named, "the file's own");
}
