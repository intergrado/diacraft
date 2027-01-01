use super::*;

#[test]
fn the_window_takes_as_many_shapes_as_one_engine_command_does() {
    assert_eq!(MAX_SHAPES, diacraft_engine::doc::MAX_SHAPES_PER_PAGE);
}
