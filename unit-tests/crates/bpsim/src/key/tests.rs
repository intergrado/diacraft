use super::*;

#[test]
fn a_number_with_another_spelling_makes_no_key() {
    for text in [
        "p",
        "r",
        "p01",
        "r+1",
        "p-1",
        "p0.s",
        "p0.s01",
        "p0.s1.r",
        "p0.s1.r01",
        "p0.s1.r1.x",
        "r1.p0",
        "p0.r1",
        "p4294967296",
        "r4294967296",
        "p0 .s1",
        "P0",
        "s1",
        "",
        ".",
    ] {
        assert_eq!(Key::read(text), None, "{text}");
    }
    assert_eq!(Key::read(" p0.s4294967295 "), Some(Key::Shape { page: 0, id: u32::MAX }));
}

#[test]
fn a_selection_of_a_drawing_names_its_resources_by_their_keys() {
    assert_eq!((Key::resource("r7"), Key::resource("r07"), Key::resource("7"), Key::resource("Clerk")), (Some(7), None, None, None));
}
