use super::*;

#[test]
fn every_way_of_drawing_fills_the_width() {
    for step in STEPS {
        assert_eq!(step.columns * step.tile * SCALE, WIDTH, "{step:?}");
    }
}

#[test]
fn more_shapes_take_smaller_tiles() {
    let counts = [1, 12, 13, 24, 25, 40, 41, 64, 65, 80, 81, 400];
    assert_eq!(counts.map(first_step), [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5]);
}

#[test]
fn a_picture_is_as_high_as_its_rows_of_tiles_and_names() {
    // 21 shapes in 5 columns: 5 rows of a tile of 128 pixels with 44 for its name.
    assert_eq!(size(21, STEPS[1]), (WIDTH, 5 * (128 + 44)));
    assert_eq!(size(0, STEPS[0]), (WIDTH, 0));
    assert_eq!(size(usize::MAX, STEPS[5]).1, u32::MAX);
    assert_eq!(first_size(21), size(21, STEPS[1]));
    assert_eq!(first_size(400), size(400, STEPS[5]));
}
