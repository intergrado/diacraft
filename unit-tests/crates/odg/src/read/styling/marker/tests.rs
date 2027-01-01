//! The table, the measures it reads and the outlines a marker's path gives.

use super::measures::Measures;
use super::outline::subpaths;
use super::{Stand, stand_in, table};

/// A solid disc or diamond: 10 when the marker is centred on the line's end, 42 when it lies on the line.
const DISC: Stand = Stand { centred: 10, plain: 42 };

/// The subpaths of a made-up outline.
type Paths = Vec<Vec<(f64, f64)>>;

/// A path of closed subpaths through `parts`, each point put at `(sx * x + 40, sy * y - 7)`.
fn path(parts: &[&[(f64, f64)]], sx: f64, sy: f64) -> String {
    let mut out = String::new();
    for part in parts {
        for (i, (x, y)) in part.iter().enumerate() {
            let command = if i == 0 { 'M' } else { 'L' };
            out.push_str(&format!("{command}{} {}", sx * x + 40.0, sy * y - 7.0));
        }
        out.push('Z');
    }
    out
}

/// The circle of radius `radius` about (100, 100) as a polygon.
fn circle(radius: f64) -> Vec<(f64, f64)> {
    (0..64)
        .map(|i| {
            let angle = std::f64::consts::TAU * f64::from(i) / 64.0;
            (100.0 + radius * angle.cos(), 100.0 + radius * angle.sin())
        })
        .collect()
}

fn number(d: &str) -> Stand {
    stand_in(Some(d)).0
}

fn both(n: u8) -> Stand {
    Stand { centred: n, plain: n }
}

#[test]
fn each_number_of_the_table_from_its_outline_mirrored_and_scaled() {
    let outer = circle(100.0);
    let inner = circle(60.0);
    let cases: Vec<(Paths, Stand)> = vec![
        (
            vec![
                vec![(0.0, 0.0), (20.0, 0.0), (0.0, 20.0)],
                vec![(80.0, 0.0), (100.0, 0.0), (100.0, 20.0)],
                vec![(0.0, 90.0), (100.0, 90.0), (100.0, 100.0), (0.0, 100.0)],
            ],
            both(27),
        ),
        (vec![vec![(0.0, 0.0), (20.0, 0.0), (20.0, 100.0), (0.0, 100.0)], vec![(80.0, 0.0), (100.0, 0.0), (100.0, 100.0), (80.0, 100.0)]], both(4)),
        // Open heads: 3, and 1 and 12 by length.
        (vec![vec![(50.0, 0.0), (0.0, 90.0), (10.0, 100.0), (50.0, 25.0), (90.0, 100.0), (100.0, 90.0)]], both(3)),
        (vec![vec![(50.0, 0.0), (0.0, 45.0), (10.0, 50.0), (50.0, 12.5), (90.0, 50.0), (100.0, 45.0)]], both(1)),
        (vec![vec![(50.0, 0.0), (0.0, 180.0), (10.0, 200.0), (50.0, 50.0), (90.0, 200.0), (100.0, 180.0)]], both(12)),
        // Hollowed backs, solid and hollow.
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 75.0), (100.0, 100.0)]], both(5)),
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 75.0), (100.0, 100.0)], vec![(50.0, 20.0), (20.0, 80.0), (50.0, 62.0), (80.0, 80.0)]], both(17)),
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 60.0), (100.0, 100.0)]], both(8)),
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 60.0), (100.0, 100.0)], vec![(50.0, 15.0), (12.0, 88.0), (50.0, 50.0), (88.0, 88.0)]], both(19)),
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 90.0), (100.0, 100.0)]], both(5)),
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (50.0, 90.0), (100.0, 100.0)], vec![(50.0, 20.0), (15.0, 85.0), (50.0, 78.0), (85.0, 85.0)]], both(17)),
        // Squares, hollow squares and bars.
        (vec![vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]], both(11)),
        (vec![vec![(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)], vec![(20.0, 20.0), (80.0, 20.0), (80.0, 80.0), (20.0, 80.0)]], both(21)),
        (vec![vec![(0.0, 0.0), (100.0, 0.0), (100.0, 10.0), (0.0, 10.0)]], both(24)),
        // Discs and diamonds.
        (vec![outer.clone()], DISC),
        (vec![outer.clone(), inner.clone()], Stand { centred: 20, plain: 41 }),
        (vec![vec![(50.0, 0.0), (100.0, 50.0), (50.0, 100.0), (0.0, 50.0)]], DISC),
        (
            vec![vec![(50.0, 0.0), (100.0, 100.0), (50.0, 200.0), (0.0, 100.0)], vec![(50.0, 20.0), (10.0, 100.0), (50.0, 180.0), (90.0, 100.0)]],
            both(22),
        ),
        (
            vec![vec![(50.0, 0.0), (100.0, 50.0), (50.0, 100.0), (0.0, 50.0)], vec![(50.0, 10.0), (10.0, 50.0), (50.0, 90.0), (90.0, 50.0)]],
            Stand { centred: 20, plain: 41 },
        ),
        // Open heads with a shaft.
        (
            vec![vec![
                (50.0, 0.0),
                (0.0, 100.0),
                (10.0, 100.0),
                (45.0, 30.0),
                (45.0, 100.0),
                (55.0, 100.0),
                (55.0, 30.0),
                (90.0, 100.0),
                (100.0, 100.0),
            ]],
            both(3),
        ),
        // Triangles, solid and hollow, by length.
        (vec![vec![(50.0, 0.0), (0.0, 100.0), (100.0, 100.0)]], both(4)),
        (vec![vec![(100.0, 0.0), (0.0, 100.0), (200.0, 100.0)]], both(2)),
        (vec![vec![(10.0, 0.0), (0.0, 30.0), (20.0, 30.0)]], both(13)),
        (vec![vec![(500.0, 0.0), (0.0, 1000.0), (1000.0, 1000.0)], vec![(500.0, 200.0), (850.0, 930.0), (150.0, 930.0)]], both(16)),
        (vec![vec![(500.0, 0.0), (0.0, 500.0), (1000.0, 500.0)], vec![(500.0, 100.0), (850.0, 465.0), (150.0, 465.0)]], both(15)),
        (vec![vec![(500.0, 0.0), (0.0, 2000.0), (1000.0, 2000.0)], vec![(500.0, 400.0), (850.0, 1860.0), (150.0, 1860.0)]], both(14)),
    ];
    for (parts, expected) in &cases {
        let parts: Vec<&[(f64, f64)]> = parts.iter().map(Vec::as_slice).collect();
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (0.01, 0.01), (-250.0, 250.0)] {
            let d = path(&parts, sx, sy);
            assert_eq!(number(&d), *expected, "{}", &d[..d.len().min(120)]);
        }
    }
}

#[test]
fn curves_and_arcs_are_flattened_to_the_same_disc() {
    let cubic = "M100 0C155 0 200 45 200 100C200 155 155 200 100 200C45 200 0 155 0 100C0 45 45 0 100 0Z";
    let arcs = "M0 100A100 100 0 1 0 200 100A100 100 0 1 0 0 100Z";
    let quads = "M100 0Q200 0 200 100Q200 200 100 200Q0 200 0 100Q0 0 100 0Z";
    for d in [cubic, arcs] {
        assert_eq!(number(d), DISC, "{d}");
    }
    // A rounded square of quadratic curves fills more of its box than a disc and is a disc still.
    assert_eq!(number(quads), DISC, "{quads}");
    let points = subpaths(arcs).unwrap();
    assert!(points[0].iter().all(|(x, y)| ((x - 100.0).hypot(y - 100.0) - 100.0).abs() < 1e-6), "{points:?}");
}

#[test]
fn the_rows_apply_in_order_and_at_their_limits() {
    let square = Measures { ratio: 1.0, starts_inside: true, ends_inside: true, apex: 1.0, share: 1.0, mean_depth: 0.5, hollow: false };
    let at = |change: &dyn Fn(&mut Measures)| {
        let mut m = square;
        change(&mut m);
        table(&m)
    };
    assert_eq!(at(&|_| ()), both(11));
    assert_eq!(at(&|m| m.starts_inside = false), both(27));
    assert_eq!(at(&|m| (m.starts_inside, m.ends_inside) = (false, false)), both(4));
    for (apex, ratio, expected) in [
        (0.44, 0.74, 1),
        (0.44, 0.75, 3),
        (0.44, 1.24, 3),
        (0.44, 1.25, 12),
        (0.45, 1.0, 5),
        (0.79, 1.0, 5),
        (0.8, 1.0, 5),
        (0.94, 1.0, 5),
        (0.95, 1.0, 11),
    ] {
        assert_eq!(at(&|m| (m.apex, m.ratio) = (apex, ratio)), both(expected), "{apex} {ratio}");
    }
    for apex in [0.45, 0.79, 0.8, 0.94] {
        assert_eq!(at(&|m| (m.apex, m.share) = (apex, 0.33)), both(8), "{apex} 0.33");
        assert_eq!(at(&|m| (m.apex, m.share) = (apex, 0.34)), both(5), "{apex} 0.34");
    }
    for share in [0.33, 0.34] {
        assert_eq!(at(&|m| (m.apex, m.share) = (0.44, share)), both(3), "0.44 {share}");
        assert_eq!(at(&|m| (m.apex, m.share) = (0.95, share)), both(4), "0.95 {share}");
    }
    assert_eq!(at(&|m| (m.share, m.ratio) = (0.9, 0.49)), both(24));
    assert_eq!(at(&|m| m.share = 0.89), DISC);
    assert_eq!(at(&|m| (m.share, m.hollow, m.ratio) = (0.69, true, 1.5)), both(22));
    assert_eq!(at(&|m| (m.share, m.hollow, m.ratio) = (0.69, true, 1.49)), Stand { centred: 20, plain: 41 });
    assert_eq!(at(&|m| (m.share, m.mean_depth) = (0.34, 0.51)), both(3));
    assert_eq!(at(&|m| (m.share, m.mean_depth) = (0.5, 0.59)), both(4));
    assert_eq!(at(&|m| (m.share, m.mean_depth, m.hollow) = (0.5, 0.59, true)), both(16));
    assert_eq!(at(&|m| (m.share, m.mean_depth) = (0.5, 0.41)), both(4));
    assert_eq!(at(&|m| (m.share, m.mean_depth) = (0.3, 0.5)), both(4));
}

#[test]
fn a_hostile_outline_is_unknown() {
    let long = format!("M0 0{}Z", " L1 1 L2 2".repeat(100_000));
    let commands = format!("M0 0{}", "L1 1".repeat(600));
    for d in ["", "M", "Z", "M5 5", "M5 5L5 5Z", "M0 0H10H0Z", "M nan 0L1 1Z", "M-1e308 0L1e308 0L0 1e308Z", "M0 0A5 5 0 0 1 0 0Z", "x y"] {
        assert_eq!(number(d), Stand::UNKNOWN, "{d}");
    }
    assert!(subpaths(&long).is_none(), "past the longest path");
    assert!(subpaths(&commands).is_none(), "past the most commands");
    assert_eq!(number(&long), Stand::UNKNOWN);
    assert_eq!(stand_in(None), (Stand::UNKNOWN, 0));
    // The points of an outline are the work done.
    // The close adds the point it goes back to.
    assert_eq!(stand_in(Some("M0 0H10V10H0Z")).1, 5);
}
