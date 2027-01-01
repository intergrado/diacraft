//! Which rows of a master say something else once its runs are numbered.

use std::collections::BTreeSet;

use super::super::each_kind::EachKind;
use super::super::kind::Kind;
use super::OfMaster;

fn others(runs: &[u32]) -> Option<BTreeSet<u32>> {
    let of = |kind: Kind| (kind == Kind::Letters).then(|| runs.to_vec());
    OfMaster::of(&EachKind::of(of)).map(|master| master.others.get(Kind::Letters).clone())
}

#[test]
fn a_run_that_stands_where_it_stood_is_no_other_row() {
    assert_eq!(others(&[]), None);
    assert_eq!(others(&[0]), None);
    assert_eq!(others(&[0, 1, 2]), None);
}

#[test]
fn a_run_on_another_row_and_a_row_that_is_gone_are_others() {
    assert_eq!(others(&[0, 1, 0]), Some(BTreeSet::from([2])));
    assert_eq!(others(&[1, 0]), Some(BTreeSet::from([0, 1])));
    assert_eq!(others(&[0, 7]), Some(BTreeSet::from([1, 7])), "row 7 has no run now");
}

#[test]
fn a_kind_whose_rows_stand_says_nothing_to_the_shapes() {
    let runs = EachKind::of(|kind| Some(if kind == Kind::Letters { vec![0, 1, 0] } else { vec![0, 1] }));
    let master = OfMaster::of(&runs).expect("the letters moved");
    assert_eq!(master.runs.get(Kind::Letters).as_deref(), Some([0, 1, 0].as_slice()));
    assert_eq!(master.runs.get(Kind::Paragraphs), &None);
    assert!(master.others.get(Kind::Paragraphs).is_empty());
}
