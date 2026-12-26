use super::*;

fn picture(width: u16, height: u16, pixel: impl Fn(u16, u16) -> [u8; 4]) -> Pixmap {
    let mut made = Pixmap::new(width, height);
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    for (to, (x, y)) in made.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut().zip(places) {
        *to = pixel(x, y);
    }
    made
}

fn pixels(image: &Pixmap) -> Vec<[u8; 4]> {
    image.data_as_u8_slice().as_chunks::<4>().0.to_vec()
}

#[test]
fn each_pixel_is_the_mean_of_those_it_covers() {
    // Two columns of black and two of white, in rows of growing alpha.
    let image = picture(4, 2, |x, y| {
        if x < 2 {
            [0, 0, 0, 255]
        } else if y == 0 {
            [255; 4]
        } else {
            [55; 4]
        }
    });
    let made = shrunk(&image, 2, 1);
    assert_eq!((made.width(), made.height()), (2, 1));
    assert_eq!(pixels(&made), [[0, 0, 0, 255], [155; 4]]);
}

#[test]
fn a_pixel_covered_in_part_counts_by_its_share() {
    let image = picture(3, 1, |x, _| if x == 0 { [90, 0, 0, 255] } else { [0, 0, 0, 255] });
    // The first of two covers all of the first and half of the second: two thirds of 90.
    assert_eq!(pixels(&shrunk(&image, 2, 1)), [[60, 0, 0, 255], [0, 0, 0, 255]]);
}

#[test]
fn a_picture_of_one_colour_stays_that_colour_at_every_size() {
    let image = picture(37, 23, |_, _| [200, 100, 50, 250]);
    for (width, height) in [(1, 1), (36, 22), (37, 5), (10, 23), (13, 7)] {
        let made = shrunk(&image, width, height);
        assert_eq!((made.width(), made.height()), (width, height));
        let found = pixels(&made);
        assert_eq!(found.len(), usize::from(width) * usize::from(height));
        assert!(found.iter().all(|pixel| *pixel == [200, 100, 50, 250]), "{width} by {height}");
    }
}

#[test]
fn a_picture_is_never_made_larger_and_never_empty() {
    let image = picture(4, 4, |x, y| [x.to_le_bytes()[0], y.to_le_bytes()[0], 0, 255]);
    assert_eq!(pixels(&shrunk(&image, 9, 9)), pixels(&image));
    let made = shrunk(&image, 0, 0);
    assert_eq!((made.width(), made.height()), (1, 1));
}
