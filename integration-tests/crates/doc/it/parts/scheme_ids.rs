//! Which schemes are DiaCraft's own, by their GUID, or by their number where the GUID is all zeros.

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

/// Another program writes zeros for every GUID. The number then tells a scheme of DiaCraft's, one that it gave.
#[test]
fn a_scheme_with_a_guid_of_zeros_is_diacrafts_by_a_number_that_it_gave() {
    let is_ours = |number: u32, guid: &str| SchemeId { scheme_enum: number, scheme_guid: Some(Arc::from(guid)) }.is_ours();
    let zeros = "{00000000-0000-0000-0000-000000000000}";
    for number in [1001, 1005, 1101, 1124, 1201, 1212] {
        assert!(is_ours(number, zeros), "{number}");
        assert!(!is_ours(number, "{00000000-0000-0000-0000-000000000001}"), "{number} with another GUID");
        assert!(!SchemeId { scheme_enum: number, scheme_guid: None }.is_ours(), "{number} with none");
    }
    for number in [0, 40, 1000, 1006, 1100, 1125, 1200, 1213, 65_534, 65_535, u32::MAX] {
        assert!(!is_ours(number, zeros), "{number}");
    }
}
