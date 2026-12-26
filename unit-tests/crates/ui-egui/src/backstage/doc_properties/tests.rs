use super::*;

/// The draft of a drawing that lists `listed` of its `total` custom properties.
fn draft(listed: usize, total: u64) -> DocProperties {
    let custom: Vec<Value> = (0..listed).map(|index| json!({"index": index, "name": "n", "type": "text", "value": "v", "editable": true})).collect();
    DocProperties::new(0, &json!({"custom": custom, "custom_total": total}))
}

/// Takes `count` of the drawing's rows away, from the first.
fn take_away(draft: &mut DocProperties, count: usize) {
    for row in draft.rows.iter_mut().take(count) {
        row.removed = true;
    }
}

#[test]
fn a_row_is_added_while_fewer_than_256_properties_stand_in_the_drawing() {
    let mut full = draft(256, 256);
    assert!(!full.takes_another());
    take_away(&mut full, 1);
    assert!(full.takes_another(), "one is taken away");
    full.add_row();
    assert!(!full.takes_another(), "256 stand again");

    // A drawing with more than the dialog lists takes a new one only when as many as stand past 255 are taken away.
    let mut past = draft(256, 300);
    take_away(&mut past, 44);
    assert!(!past.takes_another(), "256 still stand");
    take_away(&mut past, 45);
    assert!(past.takes_another());
}

#[test]
fn a_list_held_for_removals_takes_no_more_than_512_rows() {
    let mut all = draft(256, 256);
    take_away(&mut all, 256);
    for _ in 0..256 {
        assert!(all.takes_another());
        all.add_row();
    }
    assert!(!all.takes_another(), "256 stand and 512 are held");
    assert_eq!(all.rows.len(), 512);
}
