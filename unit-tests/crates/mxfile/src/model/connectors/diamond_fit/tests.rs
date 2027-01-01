use super::*;

/// A line's weight, inches, for a `strokeWidth` of `px` on a page with no scale.
fn weight(px: u32) -> f64 {
    f64::from(px) / 100.0
}

#[test]
fn a_diamond_of_the_usual_size_takes_the_long_one_on_a_thin_line_and_the_short_one_on_a_heavy_one() {
    let found: Vec<(Diamond, u8)> = [1, 2, 3, 5, 8].map(|px| filled_diamond_for(0, weight(px))).into();
    assert_eq!(found, [(Diamond::Long, 0), (Diamond::Short, 4), (Diamond::Short, 3), (Diamond::Short, 2), (Diamond::Short, 0)]);
    assert_eq!(filled_diamond_for(2, weight(1)), (Diamond::Long, 2), "a long one that is near enough is kept");
}

#[test]
fn up_to_the_third_class_each_is_within_one_size_class_of_the_hollow_one_from_1_px_to_8_px() {
    for px in 1..=8 {
        for class in 0..3 {
            let weight = weight(px);
            let (diamond, as_class) = filled_diamond_for(class, weight);
            let length = filled_length(diamond, as_class, weight);
            let low = if class == 0 { 2.0 * hollow_length(0, weight) - hollow_length(1, weight) } else { hollow_length(class - 1, weight) };
            assert!((low..=hollow_length(class + 1, weight)).contains(&length), "class {class} at {px} px: {diamond:?} {as_class} is {length} inch");
        }
    }
}

#[test]
fn the_class_a_save_says_is_read_back_as_the_same_diamond_and_class() {
    for hundredths in 1..=1200 {
        let weight = f64::from(hundredths) / 10_000.0;
        for class in CLASSES {
            let (diamond, as_class) = filled_diamond_for(class, weight);
            let said = said_diamond_class(diamond, as_class, weight);
            assert_eq!(filled_diamond_for(said, weight), (diamond, as_class), "class {class} on a line of {weight} inch");
        }
    }
}

#[test]
fn a_class_that_no_size_gives_is_said_as_the_one_read_back_nearest_and_no_weight_leaves_the_class() {
    // A long diamond of Medium size on a line of 3 px is longer than a file's sizes read as that class: the save says the one that is read back nearest to it.
    let said = said_diamond_class(Diamond::Long, 2, weight(3));
    assert_eq!(filled_diamond_for(said, weight(3)), (Diamond::Long, 3));
    for none in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(filled_diamond_for(4, none), (Diamond::Long, 4));
    }
}
