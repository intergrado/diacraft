//! The bits of `PatternFlags` and the copies a tile makes, as numbers.

use kurbo::{Point, Rect};

use super::*;

/// The colors of a tile's own marks: white stays white and black black.
const OWN: TileColours = TileColours { first: diacraft_color::Rgba::WHITE, second: diacraft_color::Rgba::BLACK };

#[test]
fn a_fills_flags_are_read_by_their_bits() {
    // 4 repeated, 4100 centred, 20484 centred and scaled, 16388 repeated and scaled, 8196 stretched; 0, 1, 2 and 65 are no fill pattern.
    assert_eq!(fill_mode(4), Some((Tiling::Repeat, false)));
    assert_eq!(fill_mode(4100), Some((Tiling::Centre, false)));
    assert_eq!(fill_mode(20484), Some((Tiling::Centre, true)));
    assert_eq!(fill_mode(16388), Some((Tiling::Repeat, true)));
    assert_eq!(fill_mode(8196), Some((Tiling::Stretch, false)));
    assert_eq!(fill_mode(4 | 0x1000 | 0x2000), Some((Tiling::Centre, false)), "both bits: centred");
    for flags in [0, 1, 2, 65, 1026, 0x1000] {
        assert_eq!(fill_mode(flags), None, "{flags}");
    }
}

#[test]
fn a_lines_flags_are_read_by_their_bits() {
    // 1 (mode 0) bent, 17 tiled, 33 stretched, 49 on top of the line, 65 bent and scaled, 81, 97, 113; 0, 2 and 4 are no line pattern.
    assert_eq!(line_mode(1), Some((Along::Bent, false)));
    assert_eq!(line_mode(17), Some((Along::Tiled, false)));
    assert_eq!(line_mode(33), Some((Along::Stretched, false)));
    assert_eq!(line_mode(49), Some((Along::OnTop, false)));
    assert_eq!(line_mode(65), Some((Along::Bent, true)));
    assert_eq!(line_mode(81), Some((Along::Tiled, true)));
    assert_eq!(line_mode(97), Some((Along::Stretched, true)));
    assert_eq!(line_mode(113), Some((Along::OnTop, true)));
    for flags in [0, 2, 4, 4100] {
        assert_eq!(line_mode(flags), None, "{flags}");
    }
}

pub(super) fn tile(width: f64, height: f64) -> Tile {
    let frame = Rect::new(0.0, 0.0, width, height);
    Tile { cell: frame, middle: frame.center(), frame, own_scale: 1.0, parts: Vec::new(), reach: frame, rows: 4 }
}

#[test]
fn repeated_copies_start_at_the_shapes_origin_and_cover_only_what_the_view_shows() {
    let t = tile(0.5, 0.5);
    let copies = t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 2.0, 1.0), None).unwrap();
    // Columns 0 to 3 and rows 0 and 1 reach the box, and each copy's place is a multiple of the tile.
    assert_eq!(copies.len(), 8);
    assert!(copies.iter().all(|a| {
        let o = *a * Point::ZERO;
        ((o.x / 0.5).round() - o.x / 0.5).abs() < 1e-9 && ((o.y / 0.5).round() - o.y / 0.5).abs() < 1e-9
    }));
    assert!(copies.iter().any(|a| *a * Point::ZERO == Point::ZERO));
    let seen = t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 200.0, 100.0), Some(Rect::new(0.0, 0.0, 1.0, 1.0))).unwrap();
    assert!(seen.len() <= 16, "only the copies the view shows: {}", seen.len());
    assert_eq!(t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 200.0, 100.0), None), Err(Why::TooMany));
}

#[test]
fn copies_are_laid_by_the_box_of_the_master_shapes() {
    let frame = Rect::new(2.0, 3.0, 6.0, 9.0);
    let t = Tile { cell: frame, middle: frame.center(), frame, own_scale: 1.0, parts: Vec::new(), reach: frame, rows: 4 };
    let near = |p: Point, q: Point| (p.x - q.x).abs() < 1e-9 && (p.y - q.y).abs() < 1e-9;

    let repeated = t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 8.0, 12.0), None).unwrap();
    assert!(repeated.iter().any(|a| near(*a * Point::new(2.0, 3.0), Point::ZERO)), "the box's corner starts at the shape's origin");
    assert!(repeated.iter().any(|a| near(*a * Point::new(2.0, 3.0), Point::new(4.0, 6.0))), "the next copy at the box's width and height");
    assert!(
        repeated.iter().any(|a| near(*a * Point::new(6.0, 9.0), Point::new(4.0, 6.0))),
        "the far corner lands at the far corner of the first box"
    );

    let centred = t.fill_copies((Tiling::Centre, false), 1.0, Rect::new(10.0, 20.0, 14.0, 30.0), None).unwrap();
    assert_eq!(centred.len(), 1);
    assert!(near(centred[0] * Point::new(4.0, 6.0), Point::new(12.0, 25.0)), "the middle of the box on the middle of the fill");

    let stretched = t.fill_copies((Tiling::Stretch, false), 1.0, Rect::new(10.0, 20.0, 14.0, 30.0), None).unwrap();
    assert_eq!(stretched.len(), 1);
    assert!(near(stretched[0] * Point::new(2.0, 3.0), Point::new(10.0, 20.0)), "the box fills the fill from its corner");
    assert!(near(stretched[0] * Point::new(6.0, 9.0), Point::new(14.0, 30.0)), "the box's far corner at the fill's");
}

/// A document with a fill pattern master `Gx1` of `flags`: a page of 0.5 by 0.25 inch at 1:1 holding a blue square, or with no master when `flags` is `None`.
fn tile_doc(flags: Option<u32>) -> diacraft_doc::Document {
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    let mut square = ShapeBuilder::new(5)
        .cell("PinX", "0.25")
        .cell("PinY", "0.125")
        .cell("Width", "0.2")
        .cell("Height", "0.2")
        .cell("LocPinX", "0.1")
        .cell("LocPinY", "0.1")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#0000FF")
        .cell("LinePattern", "0");
    for (i, (x, y)) in [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2), (0.0, 0.0)].into_iter().enumerate() {
        let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
        square = square
            .row_type("Geometry", Some(0), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
            .row_cell("Geometry", Some(0), row.clone(), "X", &x.to_string())
            .row_cell("Geometry", Some(0), row, "Y", &y.to_string());
    }
    let master = MasterBuilder::new().name("Gx1").cell("PageWidth", "0.5").cell("PageHeight", "0.25").shape(square);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new()).build();
    match (flags, doc.masters.get_mut(0)) {
        (Some(f), Some(m)) => std::sync::Arc::make_mut(m).pattern_flags = Some(f),
        _ => doc.masters = diacraft_doc::SharedVec::default(),
    }
    doc
}

#[test]
fn a_fill_patterns_tile_is_a_picture_of_its_box_with_its_mode() {
    // The tile as a PNG, its long side at most the pixels asked for, its size on paper and its mode. The box is the
    // square's, not the master page's.
    let picture = fill_tile_picture(&tile_doc(Some(4100)), "Gx1", 100, OWN).expect("a fill pattern's tile");
    assert_eq!(&picture.png[..4], b"\x89PNG");
    assert_eq!(picture.repeat, TileRepeat::Centre);
    assert!((picture.width - 0.2).abs() < 1e-9 && (picture.height - 0.2).abs() < 1e-9);
    assert_eq!(fill_tile_picture(&tile_doc(Some(4)), "Gx1", 100, OWN).map(|p| p.repeat), Some(TileRepeat::Repeat));
    // A master that is no fill pattern, and a name no master has, have none.
    assert!(fill_tile_picture(&tile_doc(Some(1)), "Gx1", 100, OWN).is_none());
    assert!(fill_tile_picture(&tile_doc(Some(4)), "Other", 100, OWN).is_none());
    assert!(fill_tile_picture(&tile_doc(None), "Gx1", 100, OWN).is_none());
}

/// A side of a tile's box shorter than a millionth of an inch on paper is an inch, from the line's place up or to the right, and a longer one stays as it is.
#[test]
fn a_side_of_no_length_is_an_inch_on_paper_whatever_the_masters_scale() {
    for own_scale in [1.0e-6, 1.0 / 1_200.0, 1.0 / 48.0, 1.0, 25.4, 1.0e4] {
        let side = 1.0 / own_scale;
        for (x, y) in [(0.0, 0.0), (-3.0, 5.0), (1.0e3, -1.0e3)] {
            for (width, height) in [(0.0, 2.0), (2.0, 0.0), (0.0, 0.0), (0.9e-6 / own_scale, 2.0), (1.1e-6 / own_scale, 2.0)] {
                let frame = Rect::new(x, y, x + width, y + height);
                let out = tile_box(frame, own_scale).unwrap();
                let expected = |length: f64| if length * own_scale < 1.0e-6 { side } else { length };
                for (got, want) in [(out.width(), expected(frame.width())), (out.height(), expected(frame.height()))] {
                    assert!(
                        got > 0.0 && (got - want).abs() <= want * 1.0e-6 + 1.0e-12 * x.abs().max(y.abs()),
                        "{frame:?} at {own_scale}: {got} and {want}"
                    );
                }
                assert_eq!((out.x0, out.y0), (frame.x0, frame.y0), "the line stands at the left or the lower edge");
                assert!(out.x1 >= frame.x1 && out.y1 >= frame.y1, "{frame:?} lies in {out:?}");
            }
        }
    }
}

#[test]
fn a_box_of_no_number_is_no_tile() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(tile_box(Rect::new(bad, 0.0, 1.0, 1.0), 1.0), Err(Why::Unusable));
        assert_eq!(tile_box(Rect::new(0.0, 0.0, 1.0, bad), 1.0), Err(Why::Unusable));
    }
    // A scale so small that an inch under it is past the largest number.
    assert_eq!(tile_box(Rect::new(0.0, 0.0, 0.0, 1.0), f64::from_bits(1)), Err(Why::Unusable));
}
