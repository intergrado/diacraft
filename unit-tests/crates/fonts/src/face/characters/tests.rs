use std::sync::Arc;

use super::*;
use crate::face::FontBytes;
use crate::synth::SynthFont;

fn face_of(font: &SynthFont) -> Face {
    Face::new(FontBytes::Shared(Arc::new(font.build())), 0).expect("a face")
}

/// A `cmap` of one subtable (platform 3, encoding 10) of `format` 12 or 13, holding `groups` as (first, last, glyph) exactly as written.
fn cmap_of(format: u16, groups: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut t = Vec::new();
    for v in [0u16, 1, 3, 10] {
        t.extend_from_slice(&v.to_be_bytes());
    }
    t.extend_from_slice(&12u32.to_be_bytes());
    t.extend_from_slice(&format.to_be_bytes());
    t.extend_from_slice(&0u16.to_be_bytes());
    let count = u32::try_from(groups.len()).unwrap();
    t.extend_from_slice(&(16 + 12 * count).to_be_bytes());
    t.extend_from_slice(&0u32.to_be_bytes());
    t.extend_from_slice(&count.to_be_bytes());
    for (first, last, glyph) in groups {
        for v in [first, last, glyph] {
            t.extend_from_slice(&v.to_be_bytes());
        }
    }
    t
}

fn with_cmap(cmap: Vec<u8>) -> SynthFont {
    let mut font = SynthFont::new("Cmap").chars("AB", 600);
    font.raw_cmap = Some(cmap);
    font
}

#[test]
fn a_face_lists_what_it_shows_without_spaces_and_marks_that_show_nothing() {
    let six = SynthFont::new("Six").chars("AB \u{20AC}\u{2153}\u{1F600}\u{AD}", 600);
    assert_eq!(face_of(&six).characters(), ['A', 'B', '\u{20AC}', '\u{2153}', '\u{1F600}']);
}

#[test]
fn a_cmap_that_claims_every_code_point_lists_at_most_two_hundred_thousand() {
    let all = face_of(&with_cmap(cmap_of(13, &[(0, 0x10_FFFF, 1)]))).characters();
    assert_eq!(all.len(), 200_000);
    assert_eq!(all.first(), Some(&'!'), "the controls and the space are left out");
    assert!(all.windows(2).all(|w| w[0] < w[1]), "in order, each once");
}

#[test]
fn a_cmap_out_of_order_and_with_doubles_lists_each_character_once_in_order() {
    let font = with_cmap(cmap_of(12, &[(0x42, 0x42, 2), (0x41, 0x41, 1), (0x42, 0x42, 2), (0x43, 0x43, 1)]));
    let got = face_of(&font).characters();
    assert!(!got.is_empty());
    assert!(got.windows(2).all(|w| w[0] < w[1]), "{got:?}");
}

/// Every entry of `codes` mapped to glyph 1.
fn with_glyph(codes: impl Iterator<Item = u32>) -> impl Iterator<Item = (u32, u32)> {
    codes.map(|code| (code, 1))
}

#[test]
fn entries_that_arrive_out_of_order_and_twice_are_listed_once_in_order() {
    let codes = [0x43, 0x41, 0x43, 0x42, 0x41];
    assert_eq!(gather(with_glyph(codes.into_iter()), 99, 99, |_, _| Some(true)), ['A', 'B', 'C']);
}

#[test]
fn the_entry_limit_and_the_character_limit_stop_the_listing() {
    let codes = || with_glyph(0x41..0x49);
    assert_eq!(gather(codes(), 3, 99, |_, _| Some(true)), ['A', 'B', 'C']);
    assert_eq!(gather(codes(), 99, 2, |_, _| Some(true)), ['A', 'B']);
    // A character that is not shown takes an entry and no place.
    assert_eq!(gather(codes(), 3, 2, |c, _| Some(c != 'A')), ['B', 'C']);
    // A surrogate or a number past the code space is no character.
    assert_eq!(gather(with_glyph([0xD800, 0x11_0000, 0x41].into_iter()), 99, 99, |_, _| Some(true)), ['A']);
    // No more is read once the work is spent.
    assert_eq!(gather(codes(), 99, 99, |c, _| (c < 'C').then_some(true)), ['A', 'B']);
}

#[test]
fn a_face_of_pictures_whose_map_claims_every_code_point_lists_nothing() {
    let mut font = SynthFont::new("All pictures").pictures("A", 600);
    font.raw_cmap = Some(cmap_of(13, &[(0, 0x10_FFFF, 1)]));
    let face = face_of(&font);
    assert_eq!(face.characters(), Vec::<char>::new());
    assert!(!face.is_broken());
}

#[test]
fn a_glyph_is_read_once_and_no_glyph_once_the_work_is_spent() {
    let face = face_of(&SynthFont::new("Ink").chars("AB", 600));
    let (mut known, mut work) = (std::collections::HashMap::new(), 100);
    let glyph = face.glyph_for('A');
    assert_eq!(face.has_ink_once(glyph, &mut known, &mut work), Some(true));
    let left = work;
    assert!(left < 100);
    assert_eq!(face.has_ink_once(glyph, &mut known, &mut work), Some(true));
    assert_eq!(work, left, "the answer is kept, not read again");
    assert_eq!(face.has_ink_once(face.glyph_for('B'), &mut known, &mut 0), None);
}

#[test]
fn a_broken_cmap_lists_nothing() {
    // The group count says 4 billion groups and the table holds none.
    let mut cmap = cmap_of(12, &[]);
    cmap.truncate(12);
    cmap.extend_from_slice(&[0, 12, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF]);
    let face = face_of(&with_cmap(cmap));
    assert_eq!(face.characters(), Vec::<char>::new());
    assert!(!face.is_broken(), "a table the reader refuses is no panic");
}

#[test]
fn a_face_of_pictures_only_lists_nothing() {
    let pictures = SynthFont::new("Pictures").pictures("AB", 600);
    assert_eq!(face_of(&pictures).characters(), Vec::<char>::new());
}

#[test]
fn the_carried_dejavu_sans_lists_thousands_and_no_control() {
    let face = Face::new(FontBytes::Static(crate::carried_dejavu_sans(false)), 0).expect("the carried face");
    let all = face.characters();
    assert!(all.len() > 5_000, "{} characters", all.len());
    assert!(!all.iter().any(|c| c.is_control() || c.is_whitespace()));
    assert!(all.windows(2).all(|w| w[0] < w[1]));
}
