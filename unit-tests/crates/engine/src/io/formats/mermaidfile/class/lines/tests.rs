use diacraft_mermaid::{ClassMark, End, Relation};

use super::{Line, line};

/// The relation from class 0 to class 1 with the marks `left` and `right`.
fn relation(left: Option<ClassMark>, right: Option<ClassMark>, is_dotted: bool) -> Relation {
    let end = |class, mark| End { class, mark, count: String::new() };
    Relation { left: end(0, left), right: end(1, right), is_dotted, label: String::new() }
}

/// A line between the two classes of [`relation`]: it is turned when it begins at the second.
fn made(master: &'static str, begin: usize, end: usize) -> Line {
    Line { master, begin, end, is_turned: begin == 1, marks: [None, None], is_dashed_cell: false }
}

#[test]
fn one_mark_names_the_master_and_says_which_class_is_at_the_begin() {
    use ClassMark::{Arrow, FilledDiamond, HollowDiamond, Triangle};
    // The class at the mark is M; the master of a triangle or an arrow draws it at its end, that of a diamond at its begin.
    for (mark, is_dotted, want) in [
        (Triangle, false, made("uml-class.generalization", 1, 0)),
        (Triangle, true, made("uml-class.realization", 1, 0)),
        (FilledDiamond, false, made("uml-class.composition", 0, 1)),
        (HollowDiamond, false, made("uml-class.aggregation", 0, 1)),
        (Arrow, false, made("uml-class.directed-association", 1, 0)),
        (Arrow, true, made("uml-class.dependency", 1, 0)),
    ] {
        assert_eq!(line(&relation(Some(mark), None, is_dotted)), want, "{mark:?} dotted {is_dotted} at the left");
        let mirrored = Line { begin: 1 - want.begin, end: 1 - want.end, is_turned: !want.is_turned, ..want };
        assert_eq!(line(&relation(None, Some(mark), is_dotted)), mirrored, "{mark:?} dotted {is_dotted} at the right");
    }
}

#[test]
fn a_relation_with_no_mark_is_an_association_from_left_to_right() {
    assert_eq!(line(&relation(None, None, false)), made("uml-class.association", 0, 1));
    let dotted = Line { is_dashed_cell: true, ..made("uml-class.association", 0, 1) };
    assert_eq!(line(&relation(None, None, true)), dotted);
}

#[test]
fn a_dotted_line_of_a_solid_master_is_dashed_and_a_dashed_master_needs_nothing() {
    assert!(line(&relation(Some(ClassMark::FilledDiamond), None, true)).is_dashed_cell);
    assert!(line(&relation(Some(ClassMark::HollowDiamond), None, true)).is_dashed_cell);
    assert!(!line(&relation(Some(ClassMark::Triangle), None, true)).is_dashed_cell);
    assert!(!line(&relation(Some(ClassMark::Arrow), None, true)).is_dashed_cell);
}

#[test]
fn of_two_marks_the_first_of_the_table_names_the_master_and_the_other_is_a_cell() {
    use ClassMark::{Arrow, FilledDiamond, HollowDiamond, Triangle};
    let both = line(&relation(Some(Triangle), Some(Triangle), false));
    assert_eq!(both, Line { marks: [Some(Triangle), None], ..made("uml-class.generalization", 1, 0) });
    let diamond = line(&relation(Some(HollowDiamond), Some(Arrow), false));
    assert_eq!(diamond, Line { marks: [None, Some(Arrow)], ..made("uml-class.aggregation", 0, 1) });
    let filled = line(&relation(Some(FilledDiamond), Some(FilledDiamond), false));
    assert_eq!(filled, Line { marks: [None, Some(FilledDiamond)], ..made("uml-class.composition", 0, 1) });
    // The triangle comes first in the table wherever it stands.
    let turned = line(&relation(Some(Arrow), Some(Triangle), false));
    assert_eq!(turned, Line { marks: [Some(Arrow), None], ..made("uml-class.generalization", 0, 1) });
}
