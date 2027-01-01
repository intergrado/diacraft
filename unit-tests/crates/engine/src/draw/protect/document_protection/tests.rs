use diacraft_doc::Document;

use super::DocumentProtection;

fn all() -> DocumentProtection {
    DocumentProtection { styles: true, shapes: true, preview: true, backgrounds: true, masters: true }
}

#[test]
fn what_is_put_is_read_back_and_a_box_that_stays_off_writes_nothing() {
    let mut doc = Document::new_blank();
    DocumentProtection::default().put(&mut doc);
    assert!(doc.passthrough.is_empty() && doc.sheet.cell("LockPreview").is_none(), "nothing to say");
    all().put(&mut doc);
    assert_eq!(DocumentProtection::of(&doc), all());
    DocumentProtection { masters: false, ..all() }.put(&mut doc);
    assert_eq!(DocumentProtection::of(&doc), DocumentProtection { masters: false, ..all() });
}

#[test]
fn only_styles_and_masters_are_judged_and_backgrounds_is_left_to_the_delete_of_a_page() {
    assert!(!DocumentProtection { shapes: true, preview: true, backgrounds: true, ..DocumentProtection::default() }.guards());
    for boxes in
        [DocumentProtection { styles: true, ..DocumentProtection::default() }, DocumentProtection { masters: true, ..DocumentProtection::default() }]
    {
        assert!(boxes.guards());
    }
}

#[test]
fn a_box_that_is_on_in_one_drawing_alone_is_not_judged() {
    assert_eq!(all().both(DocumentProtection::default()), DocumentProtection::default());
    assert_eq!(all().both(all()), all());
}
