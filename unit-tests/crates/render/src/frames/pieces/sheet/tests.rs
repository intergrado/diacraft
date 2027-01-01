use super::*;

fn part(x: f64, y: f64, width: f64, height: f64) -> Option<Rect> {
    Some(Rect::new(x, y, x + width, y + height))
}

#[test]
fn parts_of_any_size_stand_apart_on_a_picture_that_holds_them() {
    // Sizes of a page of shapes and lines: a wide one, a high one, and many small ones that repeat.
    let mut boxes = vec![part(-40.0, 7.0, 300.0, 5.0), None, part(900.0, 900.0, 4.0, 220.0)];
    boxes.extend((0..60).map(|i| part(f64::from(i) * 10.0, 3.0, 20.0 + f64::from(i % 7), 12.0 + f64::from(i % 5))));
    let sheet = Sheet::pack(&boxes, 4_096).unwrap();
    assert_eq!(sheet.places.len(), boxes.len());
    let whole = Rect::new(0.0, 0.0, f64::from(sheet.width), f64::from(sheet.height));
    let mut placed = Vec::new();
    for (asked, place) in boxes.iter().zip(&sheet.places) {
        assert_eq!(asked.is_some(), place.is_some());
        let (Some(asked), Some(place)) = (asked, place) else { continue };
        assert_eq!(place.in_view, *asked);
        assert_eq!(place.on_picture.size(), asked.size());
        assert_eq!(whole.union(place.on_picture), whole, "{place:?} lies on the picture of {whole:?}");
        let moved = place.on_picture.origin() - asked.origin();
        assert_eq!((moved.x % TILE, moved.y % TILE), (0.0, 0.0), "whole tiles from its place in the view");
        placed.push(place.on_picture);
    }
    for (i, a) in placed.iter().enumerate() {
        for b in &placed[i + 1..] {
            let apart = a.x1 + GAP <= b.x0 || b.x1 + GAP <= a.x0 || a.y1 + GAP <= b.y0 || b.y1 + GAP <= a.y0;
            assert!(apart, "{a:?} and {b:?} touch");
        }
    }
    // What rows by height cost at the most: the parts with their gaps twice, and one row as high as the highest.
    let taken: f64 = placed.iter().map(|part| (part.width() + GAP + TILE) * (part.height() + GAP + TILE)).sum();
    let most = 2.0 * taken + whole.width() * 220.0;
    assert!(whole.area() <= most, "{} pixels, at most {most}", whole.area());
}

#[test]
fn a_picture_that_would_be_too_large_is_none() {
    assert_eq!(Sheet::pack(&[part(0.0, 0.0, 101.0, 10.0)], 100), None, "too wide");
    assert_eq!(Sheet::pack(&[part(0.0, 0.0, 10.0, 101.0)], 100), None, "too high");
    let many: Vec<Option<Rect>> = (0..30).map(|_| part(0.0, 0.0, 60.0, 60.0)).collect();
    assert_eq!(Sheet::pack(&many, 100), None, "too many");
    assert!(Sheet::pack(&many[..1], 100).is_some());
}

#[test]
fn a_picture_of_nothing_is_one_pixel() {
    for boxes in [vec![], vec![None, None]] {
        let sheet = Sheet::pack(&boxes, 100).unwrap();
        assert_eq!((sheet.width, sheet.height), (1, 1));
        assert!(sheet.places.iter().all(Option::is_none));
    }
}
