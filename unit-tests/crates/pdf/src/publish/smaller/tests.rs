use super::*;

/// A picture of `side` by `side` pixels with a fine pattern, which a PNG cannot pack well.
fn noise(side: u16) -> Arc<Pixmap> {
    let mut made = Pixmap::new(side, side);
    let mut state = 7u32;
    for pixel in made.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let [_, a, b, c] = state.to_le_bytes();
        *pixel = [a, b, c, 255];
    }
    Arc::new(made)
}

fn key(image: &Pixmap) -> PictureKey {
    PictureKey { width: image.width(), height: image.height(), gray: false, hash: 1 }
}

/// What is known after a first file that draws `image` at `sizes` in inches, decoded from `file`.
fn after(image: &Arc<Pixmap>, sizes: &[f64], file: Option<&[u8]>) -> Option<Smaller> {
    let mut smaller = Smaller::default();
    if let Some(file) = file {
        smaller.came_from(image, &Arc::from(file));
    }
    for size in sizes {
        smaller.drawn(key(image), image, (*size, *size));
    }
    assert!(smaller.file_of(key(image), image).is_none(), "the first file holds its pictures as they are");
    smaller.wrote(key(image), pixmap_png(image).expect("a PNG").len());
    smaller.for_second_file()
}

fn size_of_jpeg(bytes: &[u8]) -> (u16, u16) {
    let at = bytes.windows(2).position(|pair| pair[0] == 0xff && matches!(pair[1], 0xc0..=0xc2)).expect("a frame header");
    (u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]), u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]))
}

#[test]
fn a_side_needs_150_pixels_to_the_inch_and_never_more_than_it_has() {
    assert_eq!(needed(1.0, 600), 150);
    assert_eq!(needed(1.0 + 1.0e-9, 600), 150);
    assert_eq!(needed(1.01, 600), 152);
    assert_eq!(needed(4.0, 600), 600);
    assert_eq!(needed(100.0, 600), 600);
    assert_eq!(needed(0.0, 600), 1);
    assert_eq!(needed(f64::MAX, 600), 600);
}

#[test]
fn a_picture_finer_than_it_is_drawn_is_made_smaller_for_its_largest_place() {
    let image = noise(60);
    let smaller = after(&image, &[0.1, 0.2], None).expect("a second file");
    let file = smaller.file_of(key(&image), &image).expect("a smaller picture");
    assert!(!file.jpeg);
    let header = file.bytes.get(16..24).expect("a PNG header");
    assert_eq!(header, [0, 0, 0, 30, 0, 0, 0, 30], "0.2 inches at 150 to the inch");
}

#[test]
fn a_picture_that_is_coarse_enough_needs_no_second_file() {
    let image = noise(60);
    assert!(after(&image, &[0.4], None).is_none());
    assert!(after(&image, &[0.1, 5.0], None).is_none(), "one large place is enough");
    assert!(after(&image, &[0.1, f64::NAN], None).is_none(), "a size that is no number");
}

#[test]
fn a_photograph_keeps_its_own_file_and_one_made_smaller_is_a_jpeg() {
    let image = noise(60);
    let own = jpeg_of(&image).expect("a JPEG").bytes;
    let whole = after(&image, &[0.4], Some(&own)).expect("a second file");
    let file = whole.file_of(key(&image), &image).expect("its own file");
    assert!(file.jpeg);
    assert_eq!(file.bytes, own);
    let small = after(&image, &[0.1], Some(&own)).expect("a second file");
    let file = small.file_of(key(&image), &image).expect("a smaller picture");
    assert!(file.jpeg);
    assert_eq!(size_of_jpeg(&file.bytes), (15, 15));
}

#[test]
fn what_a_camera_says_of_a_photograph_is_not_in_the_file() {
    let image = noise(60);
    let own = jpeg_of(&image).expect("a JPEG").bytes;
    let remark = b"Exif\0\0 48.8584 N, 2.2945 E";
    let said = [&own[..2], &[0xff, 0xe1, 0, 28], &remark[..], &own[2..], b"a film"].concat();
    assert_eq!(remark.len(), 26, "the segment's length counts itself");
    let file = after(&image, &[0.4], Some(&said)).and_then(|smaller| smaller.file_of(key(&image), &image)).expect("a file");
    assert_eq!(file.bytes, own);
}

#[test]
fn a_print_photograph_of_four_inks_is_written_again_in_colours() {
    let image = noise(60);
    // The frame header of a JPEG of four components, and no more.
    let four = [0xff, 0xd8, 0xff, 0xc0, 0, 20, 8, 0, 60, 0, 60, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(bare(&four).is_none());
    let file = after(&image, &[0.4], Some(&four)).and_then(|smaller| smaller.file_of(key(&image), &image)).expect("a file");
    assert!(file.jpeg && file.bytes != four);
    assert_eq!(size_of_jpeg(&file.bytes), (60, 60));
}

#[test]
fn a_picture_with_see_through_pixels_is_no_jpeg() {
    let mut image = Pixmap::new(2, 1);
    image.data_as_u8_slice_mut().copy_from_slice(&[10, 10, 10, 255, 10, 10, 10, 254]);
    assert!(jpeg_of(&image).is_none());
}

#[test]
fn a_picture_that_would_take_more_bytes_stays_as_it_is() {
    // One colour: the first file has it in a few bytes, and a photograph's file is longer.
    let mut plain = Pixmap::new(60, 60);
    plain.data_as_u8_slice_mut().fill(255);
    let plain = Arc::new(plain);
    let own = [jpeg_of(&noise(60)).expect("a JPEG").bytes, vec![0; 4_000]].concat();
    let smaller = after(&plain, &[0.4], Some(&own)).expect("a second file");
    assert!(smaller.file_of(key(&plain), &plain).is_none());
}
