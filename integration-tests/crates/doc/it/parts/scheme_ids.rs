//! Which schemes are DiaCraft's own, by their GUID.

use std::sync::Arc;

use diacraft_doc::SchemeId;

fn id(guid: Option<&str>) -> SchemeId {
    SchemeId { scheme_enum: 1001, scheme_guid: guid.map(Arc::from) }
}

#[test]
fn a_scheme_is_diacrafts_by_the_beginning_of_its_guid_in_either_letter_case() {
    let ours = SchemeId::ours(1001);
    assert_eq!((ours.scheme_enum, ours.scheme_guid.as_deref()), (1001, Some("{D1AC4AF7-0000-4000-8000-0000000003E9}")));
    assert!(ours.is_ours() && SchemeId::ours(u32::MAX).is_ours());
    assert!(id(Some("{d1ac4af7-0000-4000-8000-0000000003e9}")).is_ours());
    for guid in [
        None,
        Some(""),
        Some("{D1AC4AF7"),
        Some("D1AC4AF7-0000-4000-8000-0000000003E9"),
        Some("{D1AC4AF8-0000-4000-8000-0000000003E9}"),
        Some("{D1AC4AFé-"),
    ] {
        assert!(!id(guid).is_ours(), "{guid:?}");
    }
}
