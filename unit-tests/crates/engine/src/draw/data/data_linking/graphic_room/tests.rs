use super::*;

/// The shapes that got no data graphic are counted in the words that are said for none, one, two and a thousand.
#[test]
fn the_shapes_with_no_place_for_a_graphic_are_said_for_each_count() {
    let rest = "got no data graphic: the flat file (.fodg) this drawing is saved in has no place for one. Save the drawing as an .odg or a .diacraft file to use data graphics";
    assert_eq!(GraphicRoom::no_place(0), format!("0 linked shapes {rest}"));
    assert_eq!(GraphicRoom::no_place(1), format!("1 linked shape {rest}"));
    assert_eq!(GraphicRoom::no_place(2), format!("2 linked shapes {rest}"));
    assert_eq!(GraphicRoom::no_place(1_000), format!("1000 linked shapes {rest}"));
}
