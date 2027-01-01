use super::*;

/// The table, whole: the line ends a drawing has, what each is written as, and which of them are only the nearest kind.
#[test]
fn every_line_end_is_written_by_the_table() {
    let exact = [
        (1, "arrow"),
        (4, "triangle"),
        (16, "triangle_outline"),
        (10, "circle"),
        (42, "circle"),
        (20, "circle_outline"),
        (41, "circle_outline"),
        (22, "diamond_outline"),
        (24, "cardinality_one"),
        (25, "cardinality_exactly_one"),
        (27, "cardinality_many"),
        (28, "cardinality_one_or_many"),
        (29, "cardinality_zero_or_many"),
        (30, "cardinality_zero_or_one"),
    ];
    let nearest: [(&[u8], &str); 8] = [
        (&[3, 7, 12, 43, 44, 45], "arrow"),
        (&[2, 5, 6, 8, 13, 39], "triangle"),
        (&[14, 15, 17, 18, 19, 40], "triangle_outline"),
        (&[11], "diamond"),
        (&[21, 34, 38], "diamond_outline"),
        (&[9, 23], "bar"),
        (&[26], "cardinality_exactly_one"),
        (&[31, 32, 33, 35, 36, 37], "cardinality_zero_or_one"),
    ];
    let mut met = vec![0u8];
    assert_eq!(head_for(0.), (None, false));
    for (end, name) in exact {
        assert_eq!(head_for(f64::from(end)), (Some(name), false), "{end}");
        met.push(end);
    }
    for (ends, name) in nearest {
        for end in ends {
            assert_eq!(head_for(f64::from(*end)), (Some(name), true), "{end}");
            met.push(*end);
        }
    }
    met.sort_unstable();
    assert_eq!(met, (0..=45).collect::<Vec<u8>>(), "each of the 46 line ends stands once in the table");
    for other in [46., 254., -1., 1.5, f64::NAN] {
        assert_eq!(head_for(other), (Some("arrow"), true), "{other}");
    }
}

/// An end that is written exactly opens again as the line end it was, or as the one that looks the same.
#[test]
fn an_exact_end_reads_back_as_itself() {
    for end in 1..=45u8 {
        let (Some(name), false) = head_for(f64::from(end)) else { continue };
        let read = head_called(name).unwrap();
        assert!(!read.nearest, "{name}");
        assert!(read.end == end || matches!((end, read.end), (42, 10) | (41, 20)), "{end} reads as {}", read.end);
    }
}

#[test]
fn every_line_pattern_is_whole_dashed_or_dotted() {
    for (patterns, dash) in [(&[1][..], Dash::Solid), (&[2, 7, 8, 9, 14, 15, 16, 21, 22, 23], Dash::Dashed), (&[3, 10, 17], Dash::Dotted)] {
        for pattern in patterns {
            assert_eq!(Dash::of_pattern(f64::from(*pattern)), (dash, false), "{pattern}");
        }
    }
    for mixed in [4, 5, 6, 11, 12, 13, 18, 19, 20, 24, 254] {
        assert_eq!(Dash::of_pattern(f64::from(mixed)), (Dash::Dashed, true), "{mixed}");
    }
    for dash in [Dash::Solid, Dash::Dashed, Dash::Dotted] {
        assert_eq!(Dash::called(dash.name()), dash);
        for width in [1., 2., 4.] {
            assert_eq!(Dash::of_pattern(dash.pattern(width)), (dash, false), "{width}");
        }
    }
}
