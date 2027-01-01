use super::*;

#[test]
fn a_list_of_shades_ends_with_its_last_one_and_a_type_without_one_has_none() {
    let of = |ty| [1, 2, 3, 6, 7, 8, 9, u16::MAX].map(|set| of_type(Some(ty), set));
    assert_eq!(of("can"), [0, 40, 40, 40, 40, 40, 40, 40]);
    assert_eq!(of("cube"), [0, 20, -20, -20, -20, -20, -20, -20]);
    assert_eq!(of("quad-bevel"), [0, 20, -40, 40, 40, 40, 40, 40]);
    assert_eq!(of("mso-spt190"), [0, 20, -40, -40, -20, -20, -20, -20], "a list that goes on from another");
    assert_eq!(of("mso-spt198"), [0, 20, -40, -20, -40, -40, -40, -40]);
    assert_eq!(of("rectangle"), [0; 8]);
    assert_eq!(of_type(None, 2), 0);
    assert_eq!(of_type(Some("can"), 0), 0, "a set is counted from 1");
}

#[test]
fn only_a_shape_of_no_preset_or_of_a_drawingml_one_is_shaded_by_letters() {
    for ty in ["non-primitive", "ooxml-can", "ooxml-"] {
        assert!(is_shaded_by_letters(Some(ty)), "{ty}");
    }
    for ty in ["can", "cube", "Non-primitive", "mso-ooxml-can", ""] {
        assert!(!is_shaded_by_letters(Some(ty)), "{ty}");
    }
    assert!(!is_shaded_by_letters(None));
    assert_eq!(['H', 'I', 'J', 'K', 'S', 'h'].map(letter_shade), [Some(-40), Some(-20), Some(40), Some(20), None, None]);
}
