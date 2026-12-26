use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey};

use super::{Block, Head, Kind, Now};

const NOW: Now = Now { line: 0.01, arrows: [false, true], hidden: false };

/// An arrow of draw.io's own measures.
fn usual(kind: Kind) -> Block {
    Block { kind, rounded: false, width: 0.1, heads: [Head { size: 0.06, width: 0.2 }; 2] }
}

/// The block read back from its own rows, with `change` made to them.
fn read_back(block: &Block, change: impl Fn(&str) -> Option<&'static str>) -> Option<Block> {
    let held: HashMap<String, String> = block
        .rows()
        .into_iter()
        .filter_map(|(name, cell)| {
            Some((name.to_owned(), change(name).map_or_else(|| cell.value.as_ref().map(|v| v.text().to_owned()), |t| Some(t.to_owned()))?))
        })
        .collect();
    let text = |addr: &CellAddr| match &addr.row {
        Some(RowKey::Name(name)) => held.get(&**name).cloned(),
        _ => None,
    };
    Block::from_cells(text, |addr| text(addr)?.parse().ok())
}

/// The rows of a route through `points`.
fn route(points: &[(f64, f64)]) -> Vec<Arc<Row>> {
    let kind = |at: usize| if at == 0 { "MoveTo" } else { "LineTo" };
    points
        .iter()
        .enumerate()
        .map(|(at, p)| Row::indexed(u32::try_from(at).unwrap() + 1, Some(kind(at)), vec![("X", Cell::inches(p.0)), ("Y", Cell::inches(p.1))]))
        .collect()
}

fn made(source: &str, n: f64, unit: Option<&str>) -> Result<Cell, Infallible> {
    let cell = Cell::with_formula(source, Some(diacraft_doc::Value::number9(n)));
    Ok(if let Some(unit) = unit { cell.with_unit(unit) } else { cell })
}

#[test]
fn a_block_reads_back_from_its_rows() {
    for kind in [Kind::Arrow, Kind::Link, Kind::Straight] {
        let block = Block { rounded: true, width: 0.4, ..usual(kind) };
        assert_eq!(read_back(&block, |_| None), Some(block));
    }
}

#[test]
fn rows_that_no_writer_writes_are_no_block_or_are_held() {
    let block = usual(Kind::Arrow);
    assert_eq!(read_back(&block, |name| (name == "DiaCraftBlock").then_some("star")), None);
    assert_eq!(read_back(&block, |name| (name == "DiaCraftBlockWidth").then_some("wide")), None);
    assert_eq!(read_back(&block, |name| (name == "DiaCraftBlockEndSize").then_some("inf")), None);
    assert_eq!(read_back(&block, |name| (name == "DiaCraftBlockWidth").then_some("-3")).map(|b| b.width), Some(0.0));
}

#[test]
fn a_save_writes_the_measures_in_px_and_the_name_that_holds_them() {
    let arrow = Block { width: 0.4, ..usual(Kind::Arrow) };
    let (name, keys) = arrow.written("flexArrow", [false, true]);
    let near = |got: f64, want: f64| assert!((got - want).abs() < 1e-9, "{got} is not {want}");
    assert_eq!(
        (name, keys.iter().map(|(key, _)| *key).collect::<Vec<_>>()),
        ("flexArrow", vec!["width", "startSize", "startWidth", "endSize", "endWidth"])
    );
    for ((_, got), want) in keys.into_iter().zip([40.0, 6.0, 20.0, 6.0, 20.0]) {
        near(got, want);
    }
    let link = Block { width: 0.09, ..usual(Kind::Link) };
    let (name, keys) = link.written("link", [false, false]);
    assert_eq!((name, keys.len(), keys[0].0), ("link", 1, "width"));
    near(keys[0].1, 9.0);
}

#[test]
fn a_shape_whose_measures_draw_io_reads_from_no_key_keeps_its_name_while_it_has_them() {
    let plain = Block { heads: [Head { size: 0.1, width: 0.2 }; 2], ..usual(Kind::Straight) };
    assert_eq!(plain.written("arrow", [false, true]), ("arrow", Vec::new()));
    assert_eq!(Block { width: 0.3, ..plain.clone() }.written("arrow", [false, true]).0, "flexArrow", "a wider one");
    assert_eq!(plain.written("arrow", [false, false]).0, "flexArrow", "one with no head");
    let connector = usual(Kind::Arrow);
    assert_eq!(connector.written("arrowConnector", [true, true]).0, "arrowConnector");
    assert_eq!(Block { width: 0.3, ..connector }.written("arrowConnector", [true, true]).0, "flexArrow");
}

#[test]
fn a_route_with_repeated_points_has_the_outline_of_one_without() {
    let block = usual(Kind::Arrow);
    let drawn = |points: &[(f64, f64)]| block.drawn(&route(points), NOW, made).unwrap().expect("an outline");
    let places = |points: &[(f64, f64)]| -> Vec<(f64, f64)> {
        let number = |row: &Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
        drawn(points).outline.iter().map(|row| (number(row, "X"), number(row, "Y"))).collect()
    };
    let plain = places(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)]);
    assert_eq!(places(&[(0.0, 0.0), (0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (2.0, 1.0), (2.0, 1.0)]), plain);
    // The last place is the row that follows the width of the frame.
    let last = drawn(&[(0.0, 0.0), (2.0, 0.0), (2.0, 0.0)]);
    let text = last.outline[5].cells.get("X").and_then(|c| c.formula.text()).unwrap();
    assert!(text.starts_with("Geometry1.X3"), "{text}");
}

#[test]
fn a_route_that_is_none_or_too_long_has_no_outline() {
    let block = usual(Kind::Arrow);
    let none = |points: &[(f64, f64)]| block.drawn(&route(points), NOW, made).unwrap().is_none();
    assert!(none(&[]) && none(&[(0.0, 0.0)]));
    let long: Vec<(f64, f64)> = (0..600).map(|n| (f64::from(n), f64::from(n % 2))).collect();
    assert!(none(&long));
    assert!(!none(&long[..500]));
    let no_place = vec![Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(0.0))])];
    assert!(block.drawn(&no_place, NOW, made).unwrap().is_none());
}

#[test]
fn a_route_of_no_length_hides_the_outline() {
    let drawn = usual(Kind::Arrow).drawn(&route(&[(1.0, 1.0), (1.0, 1.0)]), NOW, made).unwrap().expect("rows");
    assert_eq!(drawn.no_show.value.as_ref().and_then(diacraft_doc::Value::number), Some(1.0));
}

#[test]
fn every_number_of_an_outline_of_wild_measures_is_finite() {
    for wild in [0.0, 1e5, f64::MAX, f64::NAN, f64::INFINITY] {
        let block = Block { width: 1e5, rounded: true, ..usual(Kind::Arrow) };
        let now = Now { line: wild, arrows: [true, true], hidden: false };
        let drawn = block.drawn(&route(&[(0.0, 0.0), (1e5, 0.0), (0.0, 1e-3), (0.0, -1e5)]), now, made).unwrap().expect("rows");
        for row in drawn.outline.iter().chain(&drawn.scratch) {
            for (name, cell) in row.cells.iter() {
                assert!(cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some_and(f64::is_finite), "{name} for a line of {wild}");
            }
        }
    }
}
