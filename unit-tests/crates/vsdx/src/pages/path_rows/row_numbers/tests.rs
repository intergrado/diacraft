//! The numbers of the rows of one path, over every small set of rows that a path and the path of its master can hold.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Row, Section};

use super::RowNumbers;

/// The rows that the bits of `set` say.
fn rows(set: u32) -> Vec<u32> {
    (0..u32::BITS).filter(|ix| set & (1 << ix) != 0).collect()
}

/// A path with the rows `drawn` and the rows `marks`, marked as deleted.
fn path(drawn: &[u32], marks: &[u32]) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    section.rows.extend(drawn.iter().map(|ix| Row::indexed(*ix, None, Vec::new())));
    section.rows.extend(marks.iter().map(|ix| Arc::new(Row { ix: Some(*ix), del: true, ..Row::default() })));
    section
}

fn numbers(drawn: &[u32], marks: &[u32]) -> RowNumbers {
    RowNumbers::of(&path(drawn, marks)).unwrap()
}

#[test]
fn the_rows_that_are_drawn_count_from_one_in_their_order() {
    for set in 0..1_u32 << 6 {
        let drawn = rows(set);
        let numbers = numbers(&drawn, &[]);
        let given: Vec<u32> = drawn.iter().map(|ix| numbers.after(*ix).unwrap()).collect();
        assert_eq!(given, (1..=u32::try_from(drawn.len()).unwrap()).collect::<Vec<_>>(), "{drawn:?}");
        assert_eq!(numbers.are_right(), given == drawn, "{drawn:?}");
        assert!((0..8).filter(|ix| !drawn.contains(ix)).all(|ix| numbers.after(ix).is_none()), "{drawn:?}: no other row has a number");
    }
}

/// What a page shows: the rows of the master that the shape does not delete, and the shape's own over them. Each is told by the number it had.
fn shown(master: &[u32], drawn: &[u32], marks: &[u32]) -> Vec<u32> {
    let mut all: Vec<u32> = master.iter().filter(|ix| !marks.contains(ix)).chain(drawn).copied().collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Of every path over the path of a master: the order of what it shows is kept, no two rows get one number, and the rows of both count from 1 without a gap.
#[test]
fn a_path_over_its_masters_shows_the_same_rows_in_the_same_order() {
    let mut refused = 0_usize;
    for (master, drawn, marks) in (0..1_u32 << 15).map(|sets| (rows(sets & 31), rows(sets >> 5 & 31), rows(sets >> 10 & 31))) {
        if drawn.iter().any(|ix| marks.contains(ix)) {
            continue;
        }
        let what = format!("{drawn:?} without {marks:?} over {master:?}");
        let below = Rc::new(numbers(&master, &[]));
        let own_first = drawn.iter().find(|ix| !master.contains(ix));
        let Some(numbers) = numbers(&drawn, &marks).over(&below) else {
            refused += 1;
            assert!(own_first.zip(master.last()).is_some_and(|(own, last)| own < last), "{what}: this path could be told");
            continue;
        };
        let after = |ix: &u32| numbers.after(*ix).unwrap_or_else(|| panic!("{what}: row {ix} has no number"));
        let mut held: Vec<u32> = master.iter().chain(&drawn).chain(&marks).copied().collect();
        held.sort_unstable();
        held.dedup();
        let mut given: Vec<u32> = held.iter().map(after).collect();
        given.sort_unstable();
        assert_eq!(given, (1..=u32::try_from(held.len()).unwrap()).collect::<Vec<_>>(), "{what}");
        let before: Vec<u32> = shown(&master, &drawn, &marks).iter().map(after).collect();
        let [master, drawn, marks] = [&master, &drawn, &marks].map(|list| list.iter().map(after).collect::<Vec<_>>());
        assert_eq!(before, shown(&master, &drawn, &marks), "{what}: what is shown, and in which order");
    }
    assert!(refused > 100, "{refused} paths have a row between two of their master's");
}

#[test]
fn a_number_that_two_rows_have_or_that_a_row_lacks_says_nothing() {
    assert_eq!(RowNumbers::of(&path(&[1, 2, 2], &[])), None);
    assert_eq!(RowNumbers::of(&path(&[1, 2], &[2])), None);
    let mut nameless = path(&[1], &[]);
    nameless.rows.push(Arc::new(Row::default()));
    assert_eq!(RowNumbers::of(&nameless), None);
}
