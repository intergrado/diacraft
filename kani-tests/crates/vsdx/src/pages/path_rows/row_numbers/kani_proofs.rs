//! Kani proofs of the numbers that the rows of a path are written with, for rows of **every** number: a path of up to three rows over one of its master's with up to three.

use super::*;

/// The most rows in each list here: with three, a row stands first, last and between two others.
const MOST: usize = 3;

/// Up to [`MOST`] rows of any numbers, rising and each once, as [`RowNumbers::of`] leaves a list. The room of the list is a fixed one, and only its length is any.
fn rising() -> Vec<u32> {
    let rows: [u32; MOST] = kani::any();
    // Rising: what `RowNumbers::of` refuses otherwise.
    kani::assume((rows[0] < rows[1]) & (rows[1] < rows[2]));
    let mut list = vec![rows[0], rows[1], rows[2]];
    let many: usize = kani::any();
    // No more than the list holds.
    kani::assume(many <= MOST);
    list.truncate(many);
    list
}

/// The place of the row `ix` in `list`.
fn place(list: &[u32], ix: u32) -> Option<usize> {
    let is_at = |at: usize| list.get(at).is_some_and(|row| *row == ix);
    match (is_at(0), is_at(1), is_at(2)) {
        (true, ..) => Some(0),
        (_, true, _) => Some(1),
        (.., true) => Some(2),
        _ => None,
    }
}

/// [`RowNumbers::after`] of a path over its master's, for **every** number: the master's rows are given 1, 2, 3 and on, the path's own go on from there, then those marked as deleted, and a number that no row
/// has is given none. So no two rows get one number, there is no gap, and the rows that are drawn stay in their order. (A number in two lists counts in the first of them; [`RowNumbers::over`] leaves none.)
#[kani::proof]
#[kani::unwind(5)]
fn the_rows_of_a_path_and_its_masters_count_from_one_without_a_gap() {
    let (master, drawn, marks) = (rising(), rising(), rising());
    let (first, second) = (master.len(), master.len() + drawn.len());
    let ix: u32 = kani::any();
    let (in_master, in_drawn, in_marks) = (place(&master, ix), place(&drawn, ix), place(&marks, ix));
    let before = in_master.or(in_drawn.map(|at| first + at)).or(in_marks.map(|at| second + at));
    let below = RowNumbers { below: None, drawn: master, marks: Vec::new() };
    let rows = RowNumbers { below: Some(Rc::new(below)), drawn, marks };
    let given = rows.after(ix);
    assert!(given.map(|given| given as usize) == before.map(|before| before + 1));
    kani::cover!(given == Some(9), "the last of nine rows");
    kani::cover!((first == MOST) & in_drawn.is_some() & (given == Some(4)), "the first row after the master's");
    kani::cover!((first == 0) & (given == Some(1)) & in_marks.is_some(), "a row marked as deleted alone");
    kani::cover!(given.is_none() & (second > 0), "a number that no row has");
    std::mem::forget(rows);
}

/// [`RowNumbers::over`] for a path and its master's, each as [`RowNumbers::of`] leaves it: it gives nothing just where a row that the path alone has stands before the master's last, and else the rows that the
/// path alone has, every one after the master's.
#[kani::proof]
#[kani::unwind(5)]
fn a_row_of_a_path_alone_never_stands_before_one_of_its_masters() {
    let (master, drawn) = (rising(), rising());
    let last = master.last().copied();
    let is_before = |at: usize| match (drawn.get(at), last) {
        (Some(row), Some(last)) => place(&master, *row).is_none() & (*row < last),
        _ => false,
    };
    let is_refused = is_before(0) | is_before(1) | is_before(2);
    let ix: u32 = kani::any();
    let is_drawn = place(&drawn, ix).is_some() & place(&master, ix).is_none();
    let is_shared = place(&drawn, ix).is_some() & place(&master, ix).is_some();
    let below = Rc::new(RowNumbers { below: None, drawn: master, marks: Vec::new() });
    let over = RowNumbers { below: None, drawn, marks: Vec::new() }.over(&below);
    assert!(over.is_none() == is_refused);
    if let Some(rows) = &over {
        assert!(place(&rows.drawn, ix).is_some() == is_drawn);
        assert!(!is_drawn | last.is_none_or(|last| ix > last));
        assert!(rows.marks.is_empty());
        kani::cover!(is_shared & !rows.drawn.is_empty(), "a path with a row of its master's and one of its own");
        kani::cover!(is_drawn & last.is_some(), "a row after the master's");
    }
    kani::cover!(is_refused, "a row between two of the master's, or before them");
    std::mem::forget((over, below));
}

/// [`RowNumbers::over`] for the rows of a path that are marked as deleted: one that the master has is the master's, and every other is kept, wherever it stands.
#[kani::proof]
#[kani::unwind(5)]
fn a_deleted_row_of_a_path_is_its_masters_or_is_kept() {
    let (master, marks) = (rising(), rising());
    let ix: u32 = kani::any();
    let (is_marked, is_the_masters) = (place(&marks, ix).is_some(), place(&master, ix).is_some());
    let below = Rc::new(RowNumbers { below: None, drawn: master, marks: Vec::new() });
    let over = RowNumbers { below: None, drawn: Vec::new(), marks }.over(&below);
    assert!(over.is_some());
    if let Some(rows) = &over {
        assert!(place(&rows.marks, ix).is_some() == (is_marked & !is_the_masters));
        assert!(rows.drawn.is_empty());
        kani::cover!(is_marked & is_the_masters, "a row of the master's that the path deletes");
        kani::cover!(is_marked & !is_the_masters, "a row marked as deleted that the master has not");
    }
    std::mem::forget((over, below));
}
