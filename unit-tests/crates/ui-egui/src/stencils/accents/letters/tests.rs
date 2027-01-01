use serde_json::json;

use super::*;
use crate::edit::scene::{MAX_SAID, Scene};

/// A rectangle whose text is `text`, on a page of its own, read as a tile reads it: what it is said to say.
fn read_of(text: &str) -> (Option<usize>, Vec<Said>) {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let id = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 4.0})).unwrap()["id"].clone();
    session.execute("shape.set_text", &json!({"id": id, "page": page, "text": text})).unwrap();
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let item = scene.items.iter().next().unwrap();
    (item.said.as_deref().map(|words| words.chars().count()), said_by(&scene, std::iter::once(item)))
}

/// A file may hold a book in one shape: its words are not laid out for a tile, and its block of words stands for them.
#[test]
fn a_shape_that_says_more_than_a_tile_lays_out_is_a_block_with_no_letters() {
    let (kept, said) = read_of("XOR");
    assert_eq!(kept, Some(3));
    assert_eq!(said.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), ["XOR"]);
    assert!(said[0].hi.0 - said[0].lo.0 > 0.1 && said[0].size > 0.05, "{said:?}");
    let (kept, said) = read_of(&"word ".repeat(20_000));
    assert_eq!(kept, Some(MAX_SAID + 1));
    assert_eq!((said.len(), said[0].text.as_str()), (1, ""), "{said:?}");
    assert!(said[0].hi.0 - said[0].lo.0 > 0.5, "{said:?}");
    // Two letters and a page of blanks are no mark.
    let (kept, said) = read_of(&format!("AB{}", " ".repeat(5_000)));
    assert_eq!((kept, said.len()), (Some(MAX_SAID + 1), 1));
}

#[test]
fn a_piece_crosses_a_box_that_it_passes_through_or_ends_in() {
    let room = ((0.0, 0.0), (4.0, 2.0));
    for (a, b, crossed) in [
        ((-1.0, 1.0), (5.0, 1.0), true),
        ((1.0, 1.0), (2.0, 1.0), true),
        ((-1.0, 1.0), (1.0, 1.0), true),
        ((-1.0, 3.0), (5.0, 3.0), false),
        // Past a corner, and through it.
        ((-1.0, 1.0), (1.5, 4.0), false),
        ((-1.0, 0.5), (1.0, 2.5), true),
        // A point, inside and outside.
        ((1.0, 1.0), (1.0, 1.0), true),
        ((9.0, 1.0), (9.0, 1.0), false),
    ] {
        assert_eq!(crosses(a, b, room), crossed, "{a:?} to {b:?}");
        assert_eq!(crosses(b, a, room), crossed, "{b:?} to {a:?}");
    }
}

/// Every piece between two places of a grid of seven by seven, and every room of a grid of four by four within it. The law is another than the code's: a piece misses a room exactly when it lies on
/// one side of it, or when all four corners of the room lie on one side of the piece's line.
#[test]
fn a_piece_crosses_a_box_exactly_when_nothing_parts_the_two() {
    let grid = || (0..7_i32).flat_map(|x| (0..7_i32).map(move |y| (x, y)));
    let at = |(x, y): (i32, i32)| (f64::from(x), f64::from(y));
    let (mut met, mut missed) = (0, 0);
    for lo in (2..5_i32).flat_map(|x| (2..5_i32).map(move |y| (x, y))) {
        for hi in (lo.0..=5).flat_map(|x| (lo.1..=5).map(move |y| (x, y))) {
            for (a, b) in grid().flat_map(|a| grid().map(move |b| (a, b))) {
                let side = |a: i32, b: i32, lo: i32, hi: i32| a.max(b) < lo || a.min(b) > hi;
                let of = |(x, y): (i32, i32)| ((b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)).signum();
                let corners = [lo, (hi.0, lo.1), hi, (lo.0, hi.1)].map(of);
                let parted =
                    side(a.0, b.0, lo.0, hi.0) || side(a.1, b.1, lo.1, hi.1) || (corners[0] != 0 && corners.iter().all(|c| *c == corners[0]));
                assert_eq!(crosses(at(a), at(b), (at(lo), at(hi))), !parted, "{a:?} to {b:?} in {lo:?} to {hi:?}");
                *if parted { &mut missed } else { &mut met } += 1;
            }
        }
    }
    assert!(met > 10_000 && missed > 10_000, "{met} met, {missed} missed");
}
