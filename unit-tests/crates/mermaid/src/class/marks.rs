//! Every mark at both ends of both lines.

use super::diagram;
use crate::ClassMark;

const LEFT: [Sign; 6] = [
    ("", None, false),
    ("<|", Some(ClassMark::Triangle), false),
    ("*", Some(ClassMark::FilledDiamond), false),
    ("o", Some(ClassMark::HollowDiamond), false),
    ("<", Some(ClassMark::Arrow), false),
    ("()", None, true),
];

const RIGHT: [Sign; 6] = [
    ("", None, false),
    ("|>", Some(ClassMark::Triangle), false),
    ("*", Some(ClassMark::FilledDiamond), false),
    ("o", Some(ClassMark::HollowDiamond), false),
    (">", Some(ClassMark::Arrow), false),
    ("()", None, true),
];

/// How a sign is written on one side of the line, the mark it is, and whether it makes a lollipop.
type Sign = (&'static str, Option<ClassMark>, bool);

#[test]
fn every_pair_of_signs_on_both_lines_is_read() {
    let mut pairs = 0;
    for (line, is_dotted) in [("--", false), ("..", true)] {
        for (left, left_mark, is_left_lollipop) in LEFT {
            for (right, right_mark, is_right_lollipop) in RIGHT {
                let body = format!("A {left}{line}{right} B");
                let found = diagram(&body);
                let relation = &found.relations[0];
                assert_eq!(relation.is_dotted, is_dotted, "{body}");
                assert_eq!((relation.left.mark, relation.right.mark), (left_mark, right_mark), "{body}");
                assert_eq!((relation.left.class, relation.right.class), (0, 1), "{body}");
                let lollipops: Vec<bool> = found.classes.iter().map(|class| class.is_lollipop).collect();
                assert_eq!(lollipops, [is_left_lollipop, is_right_lollipop], "{body}");
                pairs += 1;
            }
        }
    }
    assert_eq!(pairs, 72);
}

#[test]
fn a_mark_belongs_to_the_class_it_stands_beside_whichever_way_it_points() {
    for (body, left, right) in [
        ("A |>-- B", Some(ClassMark::Triangle), None),
        ("A --<| B", None, Some(ClassMark::Triangle)),
        ("A >-- B", Some(ClassMark::Arrow), None),
        ("A --< B", None, Some(ClassMark::Arrow)),
    ] {
        let relation = diagram(body).relations.remove(0);
        assert_eq!((relation.left.mark, relation.right.mark), (left, right), "{body}");
    }
}

#[test]
fn blanks_and_multiplicities_may_stand_round_the_marks() {
    let found = diagram("A \"1\" <| -- |> \"*\" B");
    let relation = &found.relations[0];
    assert_eq!((relation.left.mark, relation.right.mark), (Some(ClassMark::Triangle), Some(ClassMark::Triangle)));
    assert_eq!((relation.left.count.as_str(), relation.right.count.as_str()), ("1", "*"));
}
