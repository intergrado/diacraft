//! Which pixels each pass of an interlaced picture takes.

use super::{Pass, passes};

/// The width and the samples of each pass of a picture whose byte at column `x` and row `y` is `x + 8 * y`.
fn of(width: u8, height: u8) -> Vec<(usize, Vec<u8>)> {
    let samples: Vec<u8> = (0..height).flat_map(|y| (0..width).map(move |x| x + 8 * y)).collect();
    taken(&samples, usize::from(width), usize::from(height), 1)
}

/// The width and the lines of each pass of `samples`, `channels` bytes to a pixel.
fn taken(samples: &[u8], width: usize, height: usize, channels: usize) -> Vec<(usize, Vec<u8>)> {
    let lines = |pass: Pass| {
        let (mut all, mut line) = (Vec::new(), Vec::new());
        for row in samples.chunks_exact(width * channels).skip(pass.top).step_by(pass.down) {
            pass.line(row, channels, channels, &mut line);
            all.extend_from_slice(&line);
        }
        (pass.width, all)
    };
    passes(width, height, true).map(lines).collect()
}

#[test]
fn eight_by_eight_pixels_go_into_seven_passes() {
    let expected: [(usize, Vec<u8>); 7] = [
        (1, vec![0]),
        (1, vec![4]),
        (2, vec![32, 36]),
        (2, vec![2, 6, 34, 38]),
        (4, vec![16, 18, 20, 22, 48, 50, 52, 54]),
        (4, vec![1, 3, 5, 7, 17, 19, 21, 23, 33, 35, 37, 39, 49, 51, 53, 55]),
        (8, (8..16).chain(24..32).chain(40..48).chain(56..64).collect()),
    ];
    assert_eq!(of(8, 8), expected);
}

#[test]
fn a_pass_with_no_pixel_is_left_out() {
    assert_eq!(of(1, 1), [(1, vec![0])]);
    // 3 by 5: the pass that starts at the fifth column has none.
    let expected: [(usize, Vec<u8>); 6] =
        [(1, vec![0]), (1, vec![32]), (1, vec![2, 34]), (2, vec![16, 18]), (1, vec![1, 17, 33]), (3, vec![8, 9, 10, 24, 25, 26])];
    assert_eq!(of(3, 5), expected);
}

#[test]
fn a_pixel_of_several_bytes_stays_whole() {
    let samples: Vec<u8> = (0..12).collect();
    let got = taken(&samples, 2, 2, 3);
    assert_eq!(got, [(1, vec![0, 1, 2]), (1, vec![3, 4, 5]), (2, vec![6, 7, 8, 9, 10, 11])]);
}
