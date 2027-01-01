//! DiaCraft's own themes and schemes state the corner of each shadow and that it does not turn: the parts it writes are these bytes.

use diacraft_engine::theme::{catalogue, offered_schemes};

#[test]
fn every_shadow_of_a_theme_or_scheme_of_diacrafts_is_measured_from_the_centre_and_does_not_turn() {
    let themes = catalogue().iter().map(|theme| (theme.id, &*theme.bytes));
    let schemes = offered_schemes().iter().map(|scheme| (scheme.id, scheme.part_bytes()));
    let mut shadows = 0;
    for (id, bytes) in themes.chain(schemes) {
        let text = std::str::from_utf8(bytes).unwrap();
        for (at, _) in text.match_indices("<a:outerShdw ") {
            let tag = &text[at..at + text[at..].find('>').unwrap()];
            assert!(tag.ends_with(" algn=\"ctr\" rotWithShape=\"0\""), "{id}: {tag}");
            shadows += 1;
        }
    }
    assert!(shadows > 0, "the themes hold shadows");
}
