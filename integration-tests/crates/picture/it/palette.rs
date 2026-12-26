//! Fewer colours (`reduce`): the lists, the dithering and the see-through entry.

use std::collections::BTreeSet;

use diacraft_picture::{ColorFormat, Indexed, PictureError, Pixels, Reduction, reduce};

const FORMATS: [ColorFormat; 7] = [
    ColorFormat::Bilevel,
    ColorFormat::Color16,
    ColorFormat::Color256,
    ColorFormat::High16,
    ColorFormat::True24,
    ColorFormat::Gray16,
    ColorFormat::Gray256,
];

const REDUCTIONS: [Reduction; 4] = [Reduction::None, Reduction::Adaptive, Reduction::Diffusion, Reduction::Halftone];

/// The 16 colours of the Windows palette.
const SIXTEEN: [[u8; 3]; 16] = [
    [0, 0, 0],
    [128, 0, 0],
    [0, 128, 0],
    [128, 128, 0],
    [0, 0, 128],
    [128, 0, 128],
    [0, 128, 128],
    [192, 192, 192],
    [128, 128, 128],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];

/// A picture of the colours `of(x, y)`, all opaque.
fn picture(width: u32, height: u32, of: impl Fn(u32, u32) -> [u8; 3]) -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let [r, g, b] = of(x, y);
            rgba.extend([r, g, b, 255]);
        }
    }
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

/// The colour each pixel gets back.
fn colours(indexed: &Indexed) -> Vec<[u8; 3]> {
    indexed.indices.iter().map(|&i| indexed.palette[usize::from(i)]).collect()
}

fn rgb(pixels: &Pixels) -> Vec<[u8; 3]> {
    pixels.rgba().as_chunks::<4>().0.iter().map(|&[r, g, b, _]| [r, g, b]).collect()
}

/// Hundreds of colours: two ramps and their mix.
fn ramps() -> Pixels {
    picture(64, 48, |x, y| [u8::try_from(x * 4).unwrap(), u8::try_from(y * 5).unwrap(), u8::try_from((x + y) * 2).unwrap()])
}

fn mean_grey(colours: &[[u8; 3]]) -> f64 {
    colours.iter().map(|c| f64::from(c[0])).sum::<f64>() / f64::from(u32::try_from(colours.len()).unwrap())
}

#[test]
fn a_two_colour_picture_is_unchanged_in_every_reduction() {
    let two = picture(9, 5, |x, _| if x < 4 { [200, 30, 40] } else { [10, 10, 90] });
    let black_and_white = picture(9, 5, |x, y| if (x + y) % 2 == 0 { [0; 3] } else { [255; 3] });
    for format in FORMATS {
        let pixels = match format {
            // Bi-level and the greys hold their own colours only.
            ColorFormat::Bilevel | ColorFormat::Gray16 | ColorFormat::Gray256 => &black_and_white,
            _ => &two,
        };
        for reduction in REDUCTIONS {
            let indexed = reduce(pixels, format, reduction);
            assert_eq!(colours(&indexed), rgb(pixels), "{format:?} {reduction:?}");
            assert_eq!(indexed.transparent, None);
            assert_eq!((indexed.width, indexed.height), (9, 5));
        }
    }
}

#[test]
fn a_colour_picture_holds_the_entries_it_uses() {
    let two = picture(9, 5, |x, _| if x < 4 { [200, 30, 40] } else { [10, 10, 90] });
    for reduction in REDUCTIONS {
        assert_eq!(reduce(&two, ColorFormat::Color16, reduction).palette.len(), 2);
        assert_eq!(reduce(&two, ColorFormat::Color256, reduction).palette.len(), 2);
    }
}

#[test]
fn a_picture_of_no_more_colours_than_the_format_holds_keeps_its_own() {
    let sixteen = picture(16, 1, |x, _| [u8::try_from(x * 7 + 1).unwrap(), 3, 4]);
    for reduction in REDUCTIONS {
        let indexed = reduce(&sixteen, ColorFormat::Color16, reduction);
        assert_eq!(colours(&indexed), rgb(&sixteen), "{reduction:?}");
        assert_eq!(indexed.palette.len(), 16);
    }
    let all = picture(16, 16, |x, y| [u8::try_from(x * 16).unwrap(), u8::try_from(y * 16).unwrap(), 9]);
    let indexed = reduce(&all, ColorFormat::Color256, Reduction::Diffusion);
    assert_eq!(colours(&indexed), rgb(&all));
    assert_eq!(indexed.palette.len(), 256);
}

#[test]
fn bi_level_has_two_entries_black_and_white() {
    for reduction in REDUCTIONS {
        for pixels in [ramps(), picture(3, 3, |_, _| [255; 3])] {
            let indexed = reduce(&pixels, ColorFormat::Bilevel, reduction);
            assert_eq!(indexed.palette, [[0; 3], [255; 3]], "{reduction:?}");
            assert!(indexed.indices.iter().all(|&i| i < 2));
        }
    }
}

#[test]
fn the_grays_are_every_even_level_and_an_index_is_the_level() {
    let ramp = picture(256, 1, |x, _| [u8::try_from(x).unwrap(); 3]);
    let sixteen = reduce(&ramp, ColorFormat::Gray16, Reduction::None);
    assert_eq!(sixteen.palette, (0..16).map(|i| [i * 17; 3]).collect::<Vec<[u8; 3]>>());
    assert_eq!((sixteen.indices[0], sixteen.indices[8], sixteen.indices[9], sixteen.indices[255]), (0, 0, 1, 15));
    let all = reduce(&ramp, ColorFormat::Gray256, Reduction::None);
    assert_eq!(all.palette, (0..=255).map(|i| [i; 3]).collect::<Vec<[u8; 3]>>());
    assert_eq!(all.indices, (0..=255).collect::<Vec<u8>>());
    // A colour takes the grey of its lightness: 299 R + 587 G + 114 B in 1,000.
    let primaries = picture(3, 1, |x, _| [[255, 0, 0], [0, 255, 0], [0, 0, 255]][usize::try_from(x).unwrap()]);
    let grey = reduce(&primaries, ColorFormat::Gray256, Reduction::None);
    assert_eq!(grey.indices, [76, 150, 29]);
}

#[test]
fn no_reduction_takes_the_nearest_colour_of_a_fixed_list() {
    let sixteen = reduce(&ramps(), ColorFormat::Color16, Reduction::None);
    assert!(sixteen.palette.iter().all(|c| SIXTEEN.contains(c)), "{:?}", sixteen.palette);
    let greys: Vec<u8> = (1..=40).map(|k| u8::try_from((k * 255 * 2 + 41) / 82).unwrap()).collect();
    let listed = |c: &[u8; 3]| c.iter().all(|v| v % 51 == 0) || (c[0] == c[1] && c[1] == c[2] && greys.contains(&c[0]));
    let full = reduce(&ramps(), ColorFormat::Color256, Reduction::None);
    assert!(full.palette.iter().all(listed), "{:?}", full.palette);
    // 300 colours, more than the format holds, so the fixed list is used.
    let nearly_white = picture(300, 1, |x, _| [u8::try_from(x % 256).unwrap(), 255 - u8::try_from(x / 256).unwrap(), 255]);
    let white = reduce(&nearly_white, ColorFormat::Color256, Reduction::None);
    assert!(white.palette.iter().all(listed));
    assert!(white.palette.contains(&[255, 255, 255]) && white.palette.contains(&[0, 255, 255]));
}

#[test]
fn adaptive_keeps_close_to_the_picture() {
    // Two tight clusters, 40 shades each, one red and one blue.
    let clusters = picture(80, 1, |x, _| {
        let shade = u8::try_from(x % 40).unwrap() / 4;
        if x < 40 { [200 + shade, 10, 10] } else { [10, 10, 200 + shade] }
    });
    let indexed = reduce(&clusters, ColorFormat::Color16, Reduction::Adaptive);
    assert!(indexed.palette.len() <= 16);
    assert_eq!(indexed.indices.len(), 80);
    for (got, want) in colours(&indexed).iter().zip(rgb(&clusters)) {
        assert!(got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 3), "{got:?} for {want:?}");
    }
    let many = reduce(&ramps(), ColorFormat::Color256, Reduction::Adaptive);
    assert_eq!(many.indices.len(), 64 * 48);
    let error: u32 = colours(&many).iter().zip(rgb(&ramps())).map(|(g, w)| (0..3).map(|i| u32::from(g[i].abs_diff(w[i]))).sum::<u32>()).sum();
    assert!(error / (64 * 48) <= 12, "mean error of {} levels", error / (64 * 48));
}

#[test]
fn diffusion_keeps_the_mean_of_a_grey_ramp() {
    let ramp = picture(256, 128, |x, _| [u8::try_from(x).unwrap(); 3]);
    for format in [ColorFormat::Bilevel, ColorFormat::Gray16] {
        let indexed = reduce(&ramp, format, Reduction::Diffusion);
        let (got, want) = (mean_grey(&colours(&indexed)), mean_grey(&rgb(&ramp)));
        assert!((got - want).abs() <= 1.0, "{format:?}: {got} for {want}");
    }
    let nearest = reduce(&ramp, ColorFormat::Bilevel, Reduction::None);
    let diffused = reduce(&ramp, ColorFormat::Bilevel, Reduction::Diffusion);
    assert_ne!(nearest.indices, diffused.indices);
}

#[test]
fn halftone_is_an_ordered_pattern_of_8_by_8() {
    let grey = picture(16, 16, |_, _| [128; 3]);
    let indexed = reduce(&grey, ColorFormat::Bilevel, Reduction::Halftone);
    let white = indexed.indices.iter().filter(|&&i| i == 1).count();
    assert!((100..=156).contains(&white), "{white} of 256 pixels are white");
    for (at, &index) in indexed.indices.iter().enumerate() {
        let (x, y) = (at % 16, at / 16);
        assert_eq!(index, indexed.indices[(y % 8) * 16 + x % 8], "the pattern repeats every 8 pixels");
    }
    let dark = reduce(&picture(8, 8, |_, _| [32; 3]), ColorFormat::Bilevel, Reduction::Halftone);
    let light = reduce(&picture(8, 8, |_, _| [224; 3]), ColorFormat::Bilevel, Reduction::Halftone);
    assert!(dark.indices.iter().filter(|&&i| i == 1).count() < light.indices.iter().filter(|&&i| i == 1).count());
}

#[test]
fn a_see_through_pixel_has_an_entry_of_its_own_in_a_colour_picture() {
    let mut rgba = ramps().rgba().to_vec();
    rgba[..4].copy_from_slice(&[1, 2, 3, 0]);
    rgba[4..8].copy_from_slice(&[9, 9, 9, 127]);
    let pixels = Pixels::new(64, 48, rgba, (96.0, 96.0)).unwrap();
    for (format, holds) in [(ColorFormat::Color16, 16), (ColorFormat::Color256, 256)] {
        for reduction in REDUCTIONS {
            let indexed = reduce(&pixels, format, reduction);
            assert_eq!(indexed.transparent, Some(0), "{format:?} {reduction:?}");
            assert!(indexed.palette.len() <= holds, "{format:?} {reduction:?}: {}", indexed.palette.len());
            assert_eq!(indexed.palette[0], [1, 2, 3]);
            assert_eq!(indexed.indices[..2], [0, 0], "under half opacity is see-through");
            assert!(indexed.indices[2..].iter().all(|&i| i != 0 && usize::from(i) < indexed.palette.len()));
        }
    }
    let few = Pixels::new(3, 1, vec![5, 5, 5, 0, 200, 0, 0, 255, 0, 200, 0, 128], (96.0, 96.0)).unwrap();
    let indexed = reduce(&few, ColorFormat::Color256, Reduction::None);
    assert_eq!(colours(&indexed)[1..], [[200, 0, 0], [0, 200, 0]]);
    let none = Pixels::new(2, 1, vec![7, 8, 9, 0, 7, 8, 9, 0], (96.0, 96.0)).unwrap();
    let indexed = reduce(&none, ColorFormat::Color16, Reduction::Adaptive);
    assert_eq!((indexed.palette, indexed.indices, indexed.transparent), (vec![[7, 8, 9]], vec![0, 0], Some(0)));
}

#[test]
fn bi_level_and_the_grays_make_the_entry_of_the_see_through_colour_see_through() {
    // White is the see-through colour: the white entry is see-through, black stays.
    let pixels = Pixels::new(3, 1, vec![255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 255, 255], (96.0, 96.0)).unwrap();
    for reduction in REDUCTIONS {
        let indexed = reduce(&pixels, ColorFormat::Bilevel, reduction);
        assert_eq!(indexed.palette, [[0; 3], [255; 3]], "{reduction:?}");
        assert_eq!((indexed.transparent, indexed.indices), (Some(1), vec![1, 0, 1]), "{reduction:?}");
    }
    let grey = reduce(&pixels, ColorFormat::Gray16, Reduction::None);
    assert_eq!((grey.transparent, grey.palette.len()), (Some(15), 16));
    // Any other colour than black and white, a dark one too, leaves bi-level with no see-through entry.
    let dark = Pixels::new(2, 1, vec![20, 0, 0, 0, 255, 255, 255, 255], (96.0, 96.0)).unwrap();
    let indexed = reduce(&dark, ColorFormat::Bilevel, Reduction::None);
    assert_eq!((indexed.transparent, indexed.indices), (None, vec![0, 1]));
}

#[test]
fn every_index_is_in_the_palette_and_the_same_pixels_give_the_same_answer() {
    let pixels = ramps();
    for format in FORMATS {
        for reduction in REDUCTIONS {
            let indexed = reduce(&pixels, format, reduction);
            assert_eq!(indexed.indices.len(), 64 * 48, "{format:?} {reduction:?}");
            assert!(indexed.indices.iter().all(|&i| usize::from(i) < indexed.palette.len()), "{format:?} {reduction:?}");
            assert!(indexed.palette.len() <= 256);
            assert_eq!(indexed, reduce(&pixels, format, reduction), "{format:?} {reduction:?}");
        }
    }
    let sixteen: BTreeSet<[u8; 3]> = colours(&reduce(&pixels, ColorFormat::Color16, Reduction::Halftone)).into_iter().collect();
    assert!(sixteen.len() <= 16);
}

#[test]
fn a_hostile_size_is_an_error_and_not_an_allocation() {
    let refused = Pixels::new(u32::MAX, u32::MAX, Vec::new(), (96.0, 96.0));
    assert!(matches!(refused, Err(PictureError::Refused(_))), "{refused:?}");
}

#[test]
fn bi_level_takes_black_or_white_alone_as_its_see_through_colour() {
    for (color, shown) in [([255, 0, 0], false), ([0, 0, 255], false), ([254, 254, 254], false), ([0, 0, 0], true), ([255, 255, 255], true)] {
        // A black pixel, a white one and a see-through one of the colour.
        let [r, g, b] = color;
        let rgba = vec![0, 0, 0, 255, 255, 255, 255, 255, r, g, b, 0];
        let pixels = Pixels::new(3, 1, rgba, (96.0, 96.0)).unwrap();
        let indexed = reduce(&pixels, ColorFormat::Bilevel, Reduction::Adaptive);
        assert_eq!(indexed.transparent.is_some(), shown, "{color:?}");
        assert_eq!(indexed.indices[..2], [0, 1], "{color:?}: black stays black and white stays white");
    }
}
