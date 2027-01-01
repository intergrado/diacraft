use super::*;

/// A pixmap of `w` by `h` with the premultiplied pixel `f(x, y)`.
fn pixmap_of(w: u16, h: u16, f: impl Fn(usize, usize) -> [u8; 4]) -> Pixmap {
    let mut pixmap = Pixmap::new(w, h);
    let width = usize::from(w);
    for (i, slot) in pixmap.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        *slot = f(i % width, i / width);
    }
    pixmap
}

fn pixel(image: &Pixmap, x: usize, y: usize) -> [u8; 4] {
    image.data_as_u8_slice().as_chunks::<4>().0[y * usize::from(image.width()) + x]
}

/// The ink of a row, the darkness of its red channel.
fn ink_of_row(image: &Pixmap, y: usize) -> u64 {
    (0..usize::from(image.width())).map(|x| u64::from(255 - pixel(image, x, y)[0])).sum()
}

#[test]
fn a_picture_goes_down_by_the_most_steps_of_the_square_root_of_two_that_leave_a_pixel_of_it_to_each() {
    let at = |step: f64| steps(Affine::scale(step), 4000, 4000);
    assert_eq!(at(2.0), (0, 0), "shown twice its size");
    assert_eq!(at(1.0), (0, 0), "shown at its size");
    assert_eq!(at(1.0 / 1.41), (0, 0), "less than the square root of two to one");
    assert_eq!(at(1.0 / 1.42), (1, 1));
    assert_eq!(at(1.0 / 1.9), (1, 1), "rounded down, not to the nearest");
    assert_eq!(at(1.0 / 2.0), (2, 2), "one halving");
    assert_eq!(at(1.0 / 1.999_999_999), (2, 2), "a whole step but for its last bits");
    assert_eq!(at(1.0 / 2.2), (2, 2));
    assert_eq!(at(1.0 / 2.9), (3, 3));
    assert_eq!(at(1.0 / 4.0), (4, 4), "two halvings");
    assert_eq!(at(1.0 / 7.7), (5, 5));
    assert_eq!(at(0.0), (0, 0), "a side of no length is drawn as it is");
}

#[test]
fn each_way_goes_down_by_itself_and_a_turned_picture_by_its_own_ways() {
    let squeezed = Affine::scale_non_uniform(1.0 / 3.9, 1.0);
    assert_eq!(steps(squeezed, 4000, 4000), (3, 0));
    assert_eq!(steps(Affine::rotate(std::f64::consts::FRAC_PI_2) * squeezed, 4000, 4000), (3, 0), "turned a quarter");
    assert_eq!(steps(Affine::rotate(0.5) * squeezed, 4000, 4000), (3, 0), "turned by any angle");
    assert_eq!(steps(Affine::scale_non_uniform(-1.0 / 3.9, -1.0 / 2.2), 4000, 4000), (3, 2), "mirrored");
}

#[test]
fn a_side_never_goes_down_past_one_pixel() {
    let tiny = Affine::scale(1.0e-9);
    assert_eq!(steps(tiny, 1, 1), (0, 0));
    assert_eq!(steps(tiny, 2, 3), (2, 4));
    assert_eq!(steps(tiny, 644, 65_535), (20, 32));
}

#[test]
fn a_side_shorter_by_the_square_root_of_two_is_rounded_up() {
    let sides = [1, 2, 3, 4, 7, 100, 625, 645, 65_535];
    assert_eq!(sides.map(by_root_two), [1, 2, 3, 3, 5, 71, 442, 457, 46_341]);
}

#[test]
fn an_even_side_halved_is_the_average_of_each_two_pixels() {
    let image = pixmap_of(4, 2, |x, y| [(x * 10 + y * 2) as u8, 0, 0, 255]);
    let half = average(&image, 2, 1);
    assert_eq!((half.width(), half.height()), (2, 1));
    // (0 + 10 + 2 + 12) / 4 and (20 + 30 + 22 + 32) / 4, to the nearest.
    assert_eq!([pixel(&half, 0, 0)[0], pixel(&half, 1, 0)[0]], [6, 26]);
    let across = average(&image, 2, 2);
    assert_eq!((across.width(), across.height()), (2, 2));
    assert_eq!(pixel(&across, 0, 1), [7, 0, 0, 255]);
}

#[test]
fn averages_round_to_the_nearest() {
    let image = pixmap_of(2, 1, |x, _| [if x == 0 { 0 } else { 3 }, 0, 0, 255]);
    assert_eq!(pixel(&average(&image, 1, 1), 0, 0)[0], 2);
}

#[test]
fn a_clear_pixel_adds_no_color() {
    // Premultiplied: a clear pixel is all zero, whatever color it had.
    let image = pixmap_of(2, 1, |x, _| if x == 0 { [200, 0, 0, 255] } else { [0, 0, 0, 0] });
    assert_eq!(pixel(&average(&image, 1, 1), 0, 0), [100, 0, 0, 128]);
}

#[test]
fn an_odd_side_halved_keeps_its_last_pixel_and_does_not_shift() {
    // 5 pixels to 3: pixel 4, the last, is black; the others white.
    let image = pixmap_of(5, 1, |x, _| if x == 4 { [0, 0, 0, 255] } else { [255, 255, 255, 255] });
    let half = average(&image, 3, 1);
    assert_eq!(half.width(), 3);
    // The part of the side that each pixel of the half stands for is five thirds of a pixel: the last holds pixel 4 and two thirds of pixel 3.
    assert_eq!([0, 1, 2].map(|x| pixel(&half, x, 0)[0]), [255, 255, 102]);
    // The ink, and the middle of it, are those of the whole side: at (4 + 0.5) / 5 of its length.
    let ink = ink_of_row(&half, 0) as f64 * 5.0 / 3.0;
    assert!((ink - 255.0).abs() < 1.5, "the ink is kept: {ink}");
}

#[test]
fn the_ink_of_a_line_of_one_pixel_is_kept_and_in_its_place_at_both_kinds_of_step() {
    // A wide odd side halved, and made shorter by the square root of two.
    for m in [323_u16, 457] {
        for place in (0..645).step_by(7) {
            let image = pixmap_of(645, 1, |x, _| if x == place { [0, 0, 0, 255] } else { [255, 255, 255, 255] });
            let made = average(&image, m, 1);
            let n = f64::from(made.width());
            let kept = ink_of_row(&made, 0) as f64 * 645.0 / n;
            assert!((kept - 255.0).abs() < 3.0, "to {m} at {place}: {kept}");
            let middle: f64 = (0..usize::from(made.width())).map(|x| (x as f64 + 0.5) * f64::from(255 - pixel(&made, x, 0)[0])).sum::<f64>()
                / ink_of_row(&made, 0) as f64;
            let want = (place as f64 + 0.5) * n / 645.0;
            assert!((middle - want).abs() < 0.5, "to {m} at {place}: {middle} and not {want}");
        }
    }
}

#[test]
fn an_odd_step_is_made_last_and_from_a_halved_picture_as_from_the_start() {
    let image = pixmap_of(37, 21, |x, y| [((x * 7 + y * 13) % 256) as u8, ((x + y * 3) % 256) as u8, 0, 255]);
    let halved = shrunk_from(&image, (0, 0), (2, 2)).unwrap();
    let from_start = shrunk_from(&image, (0, 0), (5, 4)).unwrap();
    let from_halved = shrunk_from(&halved, (2, 2), (5, 4)).unwrap();
    assert_eq!(from_halved.data_as_u8_slice(), from_start.data_as_u8_slice());
    // 37, 19, 10 and then 8 by the square root of two; 21, 11, 6.
    assert_eq!((from_start.width(), from_start.height()), (8, 6));
    let one = shrunk_from(&image, (0, 0), (1, 0)).unwrap();
    assert_eq!((one.width(), one.height()), (27, 21));
}

#[test]
fn only_the_halvings_that_go_together_are_on_the_way() {
    assert!(on_the_way((0, 0), (6, 2)));
    assert!(on_the_way((2, 2), (6, 2)));
    assert!(on_the_way((4, 2), (7, 3)));
    assert!(on_the_way((6, 2), (7, 3)));
    assert!(on_the_way((7, 3), (7, 3)), "itself");
    assert!(!on_the_way((1, 1), (6, 2)), "an odd step is made last");
    assert!(!on_the_way((2, 0), (6, 2)), "one way was halved first: the pixels would differ");
    assert!(!on_the_way((4, 4), (6, 2)), "further down than asked");
}

#[test]
fn the_pixels_read_are_those_of_each_picture_made_smaller() {
    assert_eq!(pixels_read(5, 5, (0, 0), (0, 0)), 0);
    assert_eq!(pixels_read(5, 5, (3, 3), (3, 3)), 0);
    assert_eq!(pixels_read(5, 5, (0, 0), (2, 2)), 25);
    assert_eq!(pixels_read(5, 5, (0, 0), (4, 0)), 25 + 15);
    assert_eq!(pixels_read(5, 5, (0, 0), (1, 1)), 25);
    assert_eq!(pixels_read(5, 5, (0, 0), (3, 3)), 25 + 9);
    assert_eq!(pixels_read(3, 3, (2, 2), (4, 4)), 9);
    assert_eq!(pixels_read(3, 3, (2, 2), (5, 5)), 9 + 4);
}
