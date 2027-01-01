use super::super::fixtures::drawing;
use super::*;

/// Which of `keys` name something of [`drawing`].
fn found(keys: &[&str]) -> Vec<bool> {
    let keys: Vec<Key> = keys.iter().map(|key| Key::read(key).unwrap()).collect();
    let there = There::of(&drawing(), keys.iter().copied());
    keys.into_iter().map(|key| there.has(key)).collect()
}

#[test]
fn a_shape_is_there_by_its_page_and_its_number_inside_a_group_too() {
    assert_eq!(found(&["p0.s1", "p0.s2", "p0.s3", "p0.s4", "p5.s2"]), [true; 5]);
    assert_eq!(found(&["p0.s5", "p5.s1", "p1.s1", "p5.s4"]), [false; 4]);
}

#[test]
fn a_page_and_a_resource_are_there_by_their_numbers_and_a_role_by_both_of_its_own() {
    assert_eq!(found(&["p0", "p5", "p1"]), [true, true, false]);
    assert_eq!(found(&["r1", "r2", "r3", "r0"]), [true, true, false, false]);
    assert_eq!(found(&["p0.s2.r1", "p0.s4.r2", "p0.s2.r3", "p0.s9.r1"]), [true, true, false, false]);
}

#[test]
fn a_deleted_row_is_no_resource_and_neither_is_a_number_above_the_highest() {
    let mut doc = drawing();
    let sheet = std::sync::Arc::make_mut(&mut doc.sheet);
    let user = SectionKey::new("User", None);
    for name in ["BpmnResource_1000000", "BpmnResource_1000001", "BpmnResource_07", "BpmnResource_7_Settings"] {
        sheet.row_mut(&user, &diacraft_doc::RowKey::name(name)).unwrap();
    }
    sheet.row_mut(&user, &diacraft_doc::RowKey::name("BpmnResource_2")).unwrap().del = true;
    let mut numbers: Vec<u32> = resources(&doc).into_iter().collect();
    numbers.sort_unstable();
    assert_eq!(numbers, [1, 1_000_000]);
}
