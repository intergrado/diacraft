use super::*;

fn request() -> SaveRequest {
    SaveRequest {
        name: "Drawing1.diacraft".to_owned(),
        kinds: vec![
            SaveKind { label: "DiaCraft drawing (.diacraft)", extension: "diacraft" },
            SaveKind { label: "OpenDocument drawing (.odg)", extension: "odg" },
            crate::files::save_kinds::kind_of("vsdx").unwrap(),
        ],
        directory: None,
    }
}

#[test]
fn the_card_starts_on_the_kind_the_name_has_and_a_kind_chosen_changes_the_extension() {
    let mut card = NameCard::new(Purpose::Save, request());
    assert_eq!((card.kind, card.name.as_str()), (0, "Drawing1.diacraft"));
    card.choose_kind(2);
    assert_eq!((card.kind, card.name.as_str()), (2, "Drawing1.vsdx"));
    card.choose_kind(1);
    assert_eq!(card.name, "Drawing1.odg");
    // A name with an extension that is none of the kinds' gets the kind's added.
    card.name = "my.plan".to_owned();
    assert_eq!(card.kind_named(), None);
    card.choose_kind(2);
    assert_eq!(card.name, "my.plan.vsdx");
    let named_odg = NameCard::new(Purpose::Save, SaveRequest { name: "x.ODG".to_owned(), ..request() });
    assert_eq!(named_odg.kind, 1, "in any case");
}

#[test]
fn the_card_reads_and_changes_the_type_of_a_name_with_spaces_at_its_ends() {
    let mut card = NameCard::new(Purpose::Save, request());
    card.name = "  plan.ODG  ".to_owned();
    assert_eq!(card.answer().as_deref(), Some("plan.ODG"));
    assert_eq!(card.kind_named(), Some(1));
    card.choose_kind(2);
    assert_eq!(card.name, "plan.vsdx");
}

#[test]
fn the_card_starts_on_the_kind_of_a_suggested_name_with_spaces_at_its_ends() {
    let card = NameCard::new(Purpose::Save, SaveRequest { name: "  plan.odg\u{a0} ".to_owned(), ..request() });
    assert_eq!(card.kind, 1);
    assert_eq!(card.answer().as_deref(), Some("plan.odg"));
}

#[test]
fn a_kind_chosen_for_a_name_of_spaces_leaves_no_space_before_the_type() {
    let mut card = NameCard::new(Purpose::Save, request());
    card.name = "  my plan.  ".to_owned();
    card.choose_kind(1);
    assert_eq!(card.name, "my plan.odg");
}

#[test]
fn the_name_the_card_gives_has_a_type_of_the_kinds() {
    let mut card = NameCard::new(Purpose::Save, request());
    assert_eq!(card.answer().as_deref(), Some("Drawing1.diacraft"));
    card.name = "plan".to_owned();
    card.kind = 2;
    assert_eq!(card.answer().as_deref(), Some("plan.vsdx"), "no type: the chosen kind's");
    card.name = "plan.".to_owned();
    assert_eq!(card.answer().as_deref(), Some("plan.vsdx"));
    card.name = "plan.odg".to_owned();
    assert_eq!(card.answer().as_deref(), Some("plan.odg"), "a type of the kinds: as typed");
    for empty in ["", "   ", ".", "..."] {
        card.name = empty.to_owned();
        assert_eq!(card.answer(), None, "{empty:?}");
    }
}
