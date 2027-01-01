use super::*;

fn marks(row: &str) -> FillMarks<'_> {
    FillMarks::of_row(row).expect("marks")
}

#[test]
fn a_row_that_anyone_wrote_gives_the_four_keys_alone() {
    let marks = marks("fillStyle=hatch;shape=image;hachureGap=1e999;hachureAngle=abc;fillWeight= 2 ;link=data:x");
    assert_eq!(marks.row_text(), "fillStyle=hatch;fillWeight=2");
    for row in ["", "fillStyle=solid", "fillStyle=x;hachureGap=1", "hachureGap=1", "fillStyle=hatch ", "=;;=="] {
        assert_eq!(FillMarks::of_row(row), None, "{row}");
    }
    assert_eq!(FillMarks::of_row("fillStyle=dots;fillStyle=hatch").map(|m| m.row_text()).as_deref(), Some("fillStyle=hatch"));
}

#[test]
fn a_tie_between_two_directions_takes_the_slanted_one() {
    for (angle, pattern) in [("22.5", 5), ("-22.5", 2), ("67.5", 5), ("112.5", 2), ("157.5", 2), ("-41", 2), ("180", 6), ("-180", 6), ("1e300", 6)] {
        let row = format!("fillStyle=hatch;hachureAngle={angle};hachureGap=8;fillWeight=1");
        let found = marks(&row).pattern(1.0);
        if angle == "1e300" {
            assert!([2, 5, 6, 7].contains(&found), "{angle}: {found}");
        } else {
            assert_eq!(found, pattern, "{angle}");
        }
    }
}

#[test]
fn a_hostile_measure_or_line_width_gives_a_pattern() {
    for row in ["fillStyle=dots;hachureGap=1e308;fillWeight=1e308", "fillStyle=cross-hatch;hachureGap=1e-308;fillWeight=1e308", "fillStyle=zigzag"] {
        for width in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MAX] {
            assert!((2..=24).contains(&marks(row).pattern(width)), "{row} {width}");
        }
    }
}

#[test]
fn a_pattern_of_the_table_is_read_back_but_for_three_stipples() {
    for pattern in 2..=24u8 {
        let keys = FillMarks::of_pattern(pattern).expect("keys");
        let back = if matches!(pattern, 17 | 18 | 24) { 9 } else { pattern };
        assert_eq!(keys.pattern(1.0), back, "{pattern}: {}", keys.row_text());
        assert_eq!(FillMarks::of_row(&keys.row_text()), Some(keys), "{pattern}");
    }
    for none in [0, 1, 25, 40, 254, 255] {
        assert_eq!(FillMarks::of_pattern(none), None, "{none}");
    }
}
