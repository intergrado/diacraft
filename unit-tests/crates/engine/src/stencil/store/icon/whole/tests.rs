use super::*;

/// A small PNG of one colour, as a picture an icon may hold.
fn png_picture() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 4, 4);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[10_u8, 20, 30, 255].repeat(16)).unwrap();
        writer.finish().unwrap();
    }
    out
}

/// A bitmap of `width` by `rows` pixels at `bits` a pixel: a header of 40 bytes, its palette, its rows padded to four bytes and, when `mask`, its 1-bit mask.
fn bitmap(width: u32, rows: u32, bits: u16, mask: bool) -> Vec<u8> {
    let entries = if bits <= 8 { 1_usize << bits } else { 0 };
    let stride = usize::try_from((u64::from(width) * u64::from(bits)).div_ceil(32) * 4).unwrap();
    let mask_stride = usize::try_from(u64::from(width).div_ceil(32) * 4).unwrap();
    let mut out = Vec::new();
    out.extend_from_slice(&40_u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&(2 * rows).to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(&0_u32.to_le_bytes());
    out.extend_from_slice(&[0; 20]);
    out.resize(40 + entries * 4, 0);
    out.resize(out.len() + stride * usize::try_from(rows).unwrap(), 0);
    if mask {
        out.resize(out.len() + mask_stride * usize::try_from(rows).unwrap(), 0);
    }
    out
}

/// An ICO of `entries`, each `(width, height, planes, bits, picture)`; each picture follows the directory.
fn ico(entries: &[(u8, u8, u16, u16, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&u16::try_from(entries.len()).unwrap().to_le_bytes());
    let mut at = 6 + 16 * entries.len();
    for &(width, height, planes, bits, picture) in entries {
        out.extend_from_slice(&[width, height, 0, 0]);
        out.extend_from_slice(&planes.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(&u32::try_from(picture.len()).unwrap().to_le_bytes());
        out.extend_from_slice(&u32::try_from(at).unwrap().to_le_bytes());
        at += picture.len();
    }
    for &(_, _, _, _, picture) in entries {
        out.extend_from_slice(picture);
    }
    out
}

/// The icon DiaCraft writes for a master: 32 by 32, 32 bits, one plane, its 1-bit mask after the pixels.
fn own_icon() -> Vec<u8> {
    let picture = bitmap(32, 32, 32, true);
    assert_eq!(picture.len(), 40 + 32 * 32 * 4 + 32 * 4);
    ico(&[(32, 32, 1, 32, &picture)])
}

/// An ICO of one PNG picture.
fn png_icon() -> Vec<u8> {
    let png = png_picture();
    ico(&[(4, 4, 1, 32, &png)])
}

#[test]
fn dia_crafts_own_icon_is_a_whole_ico() {
    assert!(whole_ico(&own_icon()));
}

#[test]
fn an_ico_that_holds_a_png_is_a_whole_ico() {
    assert!(whole_ico(&png_icon()));
}

#[test]
fn a_bare_png_is_no_whole_ico() {
    assert!(!whole_ico(&png_picture()));
}

#[test]
fn a_bitmap_with_no_mask_is_no_whole_ico() {
    let picture = bitmap(32, 32, 32, false);
    assert!(!whole_ico(&ico(&[(32, 32, 1, 32, &picture)])));
}

#[test]
fn a_directory_entry_of_no_planes_is_a_whole_ico() {
    let picture = bitmap(32, 32, 32, true);
    assert!(whole_ico(&ico(&[(32, 32, 0, 32, &picture)])));
    assert!(!whole_ico(&ico(&[(32, 32, 2, 32, &picture)])));
}

#[test]
fn a_bitmap_counts_its_palette_and_pads_its_rows() {
    let picture = bitmap(5, 3, 1, true);
    assert_eq!(picture.len(), 40 + 2 * 4 + 3 * 4 + 3 * 4);
    assert!(whole_ico(&ico(&[(5, 3, 1, 1, &picture)])));
    let mut short = picture.clone();
    short.pop();
    assert!(!whole_ico(&ico(&[(5, 3, 1, 1, &short)])));
}

#[test]
fn a_bitmap_height_other_than_twice_the_picture_is_no_whole_ico() {
    let mut picture = bitmap(32, 32, 32, true);
    picture[8..12].copy_from_slice(&32_i32.to_le_bytes());
    assert!(!whole_ico(&ico(&[(32, 32, 1, 32, &picture)])));
}

#[test]
fn every_cut_of_a_whole_ico_is_no_whole_ico() {
    for full in [own_icon(), png_icon()] {
        for cut in 0..full.len() {
            assert!(!whole_ico(&full[..cut]), "cut to {cut} bytes");
        }
    }
}

#[test]
fn an_entry_past_the_end_is_no_whole_ico() {
    let mut far = own_icon();
    far[14..18].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(!whole_ico(&far), "a picture of the largest size");
    let mut far = own_icon();
    far[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(!whole_ico(&far), "a picture at the largest offset");
    let mut inside = own_icon();
    inside[18..22].copy_from_slice(&6_u32.to_le_bytes());
    assert!(!whole_ico(&inside), "a picture in the directory");
}

#[test]
fn counts_and_sizes_at_their_largest_are_no_whole_ico() {
    let mut count = own_icon();
    count[4..6].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(!whole_ico(&count), "the largest count in a short file");
    let mut width = own_icon();
    width[26..30].copy_from_slice(&i32::MAX.to_le_bytes());
    assert!(!whole_ico(&width), "the largest width");
    let mut height = own_icon();
    height[30..34].copy_from_slice(&i32::MAX.to_le_bytes());
    assert!(!whole_ico(&height), "the largest height");
    let mut bits = own_icon();
    bits[36..38].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(!whole_ico(&bits), "the most bits");
    let mut size = own_icon();
    size[14..18].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(!whole_ico(&size), "the largest picture size");
}
