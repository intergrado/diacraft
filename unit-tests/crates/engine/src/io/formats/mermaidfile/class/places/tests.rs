use diacraft_mermaid::{ClassDiagram, ClassMark, Direction, End, Relation};

use super::{between_ranks, of, pairs};
use crate::graphpage::arrange::Drawn;

fn end(class: usize, mark: Option<ClassMark>) -> End {
    End { class, mark, count: String::new() }
}

fn relation(left: End, right: End) -> Relation {
    Relation { left, right, is_dotted: false, label: String::new() }
}

/// `0 <|-- 1`, `2 --|> 3`, `4 <|--|> 5` and `6 *-- 7`, read in `direction`.
fn diagram(direction: Direction) -> ClassDiagram {
    let triangle = Some(ClassMark::Triangle);
    let relations = vec![
        relation(end(0, triangle), end(1, None)),
        relation(end(2, None), end(3, triangle)),
        relation(end(4, triangle), end(5, triangle)),
        relation(end(6, Some(ClassMark::FilledDiamond)), end(7, None)),
    ];
    ClassDiagram { direction, relations, ..ClassDiagram::default() }
}

#[test]
fn a_general_class_stands_above_the_special_one_whichever_way_the_diagram_runs_up_or_down() {
    // Downward, the first rank is at the top, so the class at the triangle leads.
    assert_eq!(pairs(&diagram(Direction::TopToBottom)), [(0, 1), (3, 2), (4, 5), (6, 7)]);
    // Upward, the last rank is at the top, so the class at the triangle follows.
    assert_eq!(pairs(&diagram(Direction::BottomToTop)), [(1, 0), (2, 3), (4, 5), (6, 7)]);
}

#[test]
fn a_diagram_that_runs_across_follows_the_text() {
    for direction in [Direction::LeftToRight, Direction::RightToLeft] {
        assert_eq!(pairs(&diagram(direction)), [(0, 1), (2, 3), (4, 5), (6, 7)]);
    }
}

#[test]
fn a_multiplicity_leaves_the_ranks_an_inch_apart() {
    let mut chart = diagram(Direction::TopToBottom);
    assert!((between_ranks(&chart, &Drawn::default(), false) - 50.0 / 96.0).abs() < 1.0e-12);
    if let Some(first) = chart.relations.first_mut() {
        first.right.count = "*".to_owned();
    }
    assert!((between_ranks(&chart, &Drawn::default(), false) - 1.0).abs() < 1.0e-12);
}

/// Whatever the number of classes: a grid breaks its rows at another place for each.
#[test]
fn the_classes_of_a_rank_stand_in_the_order_they_were_made() {
    for count in 2..=12 {
        for direction in [Direction::TopToBottom, Direction::BottomToTop, Direction::LeftToRight, Direction::RightToLeft] {
            let relations = (1..=count).map(|special| relation(end(0, None), end(special, None))).collect();
            let places = of(&ClassDiagram { direction, relations, ..ClassDiagram::default() }, &vec![(1.0, 0.5); count + 1], &Drawn::default());
            assert_eq!(places.refused, None);
            let level = matches!(direction, Direction::LeftToRight | Direction::RightToLeft);
            for pair in places.corners[1..].windows(2) {
                let (before, after) = (pair[0], pair[1]);
                // From left to right, or from the top down.
                let in_order = if level { before.1 > after.1 } else { before.0 < after.0 };
                assert!(in_order, "{count} in {direction:?}: {before:?} and {after:?}");
            }
        }
    }
}
