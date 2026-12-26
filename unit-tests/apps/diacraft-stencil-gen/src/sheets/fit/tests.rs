use super::*;

/// A drawing whose pixels are noise in `shades` shades of grey, as wide as eight of `step`'s tiles: the smaller the tiles, the fewer the bytes.
fn noise(step: Step, shades: u32) -> Drawing {
    let width = step.tile * 8;
    let mut state = 0x9E37_79B9_u32;
    let rgba = (0..width * width)
        .flat_map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let grey = u8::try_from(state % shades * (255 / shades)).unwrap();
            [grey, grey, grey, 255]
        })
        .collect();
    Drawing { width, height: width, rgba, tiles: Vec::new(), skipped: Vec::new() }
}

#[test]
fn a_picture_past_its_limit_is_drawn_with_smaller_tiles() {
    let mut tried = Vec::new();
    let draw = |step: Step| {
        tried.push(step);
        Ok(noise(step, 64))
    };
    let largest = noise(STEPS[0], 64);
    let first = picture::encode_transparent(largest.width, largest.height, &largest.rgba, 64).unwrap();
    let fitted = within(1, first.len() - 1, draw).unwrap();
    assert_eq!(tried[..2], STEPS[..2]);
    assert!(fitted.png.len() < first.len() && fitted.step != STEPS[0], "{:?}", fitted.step);
}

#[test]
fn a_picture_starts_with_the_way_for_its_number_of_shapes_and_a_limit_it_cannot_meet_is_an_error() {
    let mut tried = Vec::new();
    let draw = |step: Step| {
        tried.push(step);
        Ok(noise(step, 64))
    };
    let why = within(70, 10, draw).err().unwrap();
    assert_eq!(tried, STEPS[4..]);
    assert!(why.contains("past the limit of 10"), "{why}");
}

#[test]
fn the_smallest_tiles_take_fewer_colours_before_they_give_up() {
    let last = STEPS[STEPS.len() - 1];
    let drawing = noise(last, 64);
    let bytes = |colours| picture::encode_transparent(drawing.width, drawing.height, &drawing.rgba, colours).unwrap().len();
    assert!(bytes(32) < bytes(64));
    let fitted = within(400, bytes(32), |step| Ok(noise(step, 64))).unwrap();
    assert_eq!((fitted.step, fitted.png.len()), (last, bytes(32)));
}
