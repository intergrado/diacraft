use super::*;

#[test]
fn every_mark_of_the_table_reads_back_as_its_end() {
    for (end, name, filled) in [
        (0.0, "none", true),
        (5.0, "classic", true),
        (17.0, "classic", false),
        (22.0, "diamondThin", false),
        (f64::NAN, "none", true),
        (999.0, "none", true),
    ] {
        assert_eq!(arrow(end), (name, filled), "{end}");
    }
    assert_eq!(arrow(13.0), ("classic", true), "a mark the reader has no name for is the default one");
    for end in [0.0, 1.0, 5.0, 17.0, 22.0, 40.0] {
        assert!(has_mark(end), "{end}");
    }
    for end in [2.0, 13.0, 41.0] {
        assert!(!has_mark(end), "{end}");
    }
}

/// A copy says that a one-dimensional group with a glued end was written as a line, as a save does, for one group and for more.
#[test]
fn a_group_written_as_a_line_is_told_for_one_and_for_two() {
    let mut written = Written::default();
    written.note("drawio_write_group_as_line", || "one".to_owned());
    assert_eq!(
        copy_notes(&written),
        ["1 one-dimensional group with a glued end was written as a line, without its members, because a line has no place for them"]
    );
    written.note("drawio_write_group_as_line", || "two".to_owned());
    assert_eq!(
        copy_notes(&written),
        ["2 one-dimensional groups with a glued end were written as lines, without their members, because a line has no place for them"]
    );
}

/// The notes of a copy that could not keep what a shape has, for one, two and a thousand shapes, and none for none.
#[test]
fn what_a_copy_could_not_keep_is_said_for_each_count() {
    let cases = [
        (
            "drawio_write_outline_as_box",
            "shape whose outline could not be written was written as a rectangle",
            "shapes whose outlines could not be written were written as rectangles",
        ),
        (
            "drawio_write_holes_unsettled",
            "shape was written part by part, because its holes could not be worked out, so a hole in it may show filled",
            "shapes were written part by part, because their holes could not be worked out, so a hole in them may show filled",
        ),
        (
            "drawio_write_route_cut",
            "connector was written with a straight or shortened route, because its route could not be written whole",
            "connectors were written with a straight or shortened route, because their routes could not be written whole",
        ),
        (
            "drawio_write_points_dropped",
            "shape was written without its connection points, because it had more than could be written",
            "shapes were written without their connection points, because they had more than could be written",
        ),
        (
            "drawio_write_picture_dropped",
            "picture of a kind the diagram does not hold was written as a rectangle",
            "pictures of a kind the diagram does not hold were written as rectangles",
        ),
        (
            "drawio_write_link_dropped",
            "link was not written: a copy keeps only a shape's first link, when it is a web or email address",
            "links were not written: a copy keeps only a shape's first link, when it is a web or email address",
        ),
    ];
    for (class, one, many) in cases {
        let mut written = Written::default();
        assert_eq!(copy_notes(&written), Vec::<String>::new());
        for n in 1..=1_000 {
            written.note(class, || "x".to_owned());
            if n == 1 {
                assert_eq!(copy_notes(&written), [format!("1 {one}")]);
            }
            if n == 2 || n == 1_000 {
                assert_eq!(copy_notes(&written), [format!("{n} {many}")]);
            }
        }
    }
}
