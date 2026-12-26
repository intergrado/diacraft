//! The scale of a picture, and the two limits of a page: bytes and time. No test waits, and none asserts time.

use std::time::Duration;

use diacraft_render::Limits;
use serde_json::{Value, json};

use super::{MOST_BYTES, picture, picture_limits, scale_for};
use crate::{EngineError, Session};

/// The sides of a page of `width` by `height` inches at `scale`, rounded up as `View::fit_page` rounds them.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "positive whole numbers far below u32::MAX")]
fn sides(width: f64, height: f64, scale: f64) -> (u32, u32) {
    let side = |inches: f64| (inches * scale).ceil().max(1.0) as u32;
    (side(width), side(height))
}

#[test]
fn the_longer_side_is_max_side_and_neither_is_past_it() {
    for tenths in 10..=2000_u32 {
        let longer = f64::from(tenths) / 10.0;
        for max_side in [32, 33, 1000, 1024, 4096] {
            for (width, height) in [(longer, 1.0), (1.0, longer)] {
                let scale = scale_for(width, height, max_side).unwrap();
                let (x, y) = sides(width, height, scale);
                assert_eq!(x.max(y), max_side, "{width} by {height} inches, max_side {max_side}: {x} by {y}");
                assert!(x >= 1 && y >= 1, "{width} by {height} inches, max_side {max_side}: {x} by {y}");
            }
        }
    }
}

#[test]
fn a_size_that_is_no_positive_finite_number_has_no_scale() {
    for (width, height) in [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (f64::NAN, 1.0), (1.0, f64::NAN), (f64::INFINITY, 1.0), (1.0, f64::INFINITY)] {
        assert_eq!(scale_for(width, height, 1024), None, "{width} by {height}");
    }
    assert_eq!(scale_for(8.5, 11.0, 0), None);
    // A page so small that no finite number of pixels to the inch can make it `max_side` long.
    assert_eq!(scale_for(f64::MIN_POSITIVE / 1.0e10, f64::MIN_POSITIVE / 1.0e10, 1024), None);
}

/// A drawing with a rectangle that holds `words`, and a second one that holds others.
fn drawing() -> Session {
    crate::measure::use_bundled_fonts();
    let mut s = Session::isolated();
    let run = |s: &mut Session, id: &str, params: Value| s.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
    run(&mut s, "file.new", json!({}));
    for (n, words) in [(1, "A page"), (2, "Another")] {
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2 * n, "y": 2}));
        run(&mut s, "shape.set_text", json!({"id": n, "text": words}));
    }
    s
}

/// The refusal of a picture of the first page, within `limits` and at most `most_bytes`.
fn refusal(s: &Session, most_bytes: usize, limits: Limits) -> String {
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap();
    match picture(doc, page, 1024, most_bytes, limits).map(|made| made.png.len()) {
        Err(EngineError::Failed { msg, .. }) => msg,
        other => panic!("expected a refusal of the page, got {other:?}"),
    }
}

#[test]
fn a_picture_over_the_byte_limit_is_refused_with_its_size() {
    let words = refusal(&drawing(), 1000, picture_limits());
    assert!(words.starts_with("the picture is "), "{words}");
    assert!(words.ends_with(" and at most 1000 bytes are sent: ask for a smaller `max_side`"), "{words}");
}

#[test]
fn a_page_that_passes_its_time_is_refused_in_words() {
    let s = drawing();
    let words = "the page takes longer than 20 seconds to draw";
    let no_time = Limits { frame_time: Some(Duration::ZERO), ..picture_limits() };
    assert_eq!(refusal(&s, MOST_BYTES, no_time), words, "the time of the page");
    let no_time_for_text = Limits { text_time: Some(Duration::ZERO), ..picture_limits() };
    assert_eq!(refusal(&s, MOST_BYTES, no_time_for_text), words, "the time of the text");
}

#[test]
fn sizes_in_the_words_of_a_refusal_are_in_the_unit_that_suits_them() {
    let mib = 1024 * 1024;
    assert_eq!(super::size_words(MOST_BYTES), "4 MiB");
    assert_eq!(super::size_words(6 * mib + mib / 5), "6.2 MiB");
    assert_eq!(super::size_words(4 * mib + 1), "4.1 MiB", "a picture over the limit is never said to be the limit");
    assert_eq!(super::size_words(1000), "1000 bytes");
    assert_eq!(super::size_words(2048), "2 KiB");
}
