//! Which masters of two drawings are paired.

use std::sync::Arc;

use diacraft_doc::{Master, Shape, SharedVec};

use super::MasterPairs;

const RED: &str = "{A1000000-0001-4001-8000-000000000001}";
const GREEN: &str = "{A3000000-0003-8003-8000-000000000003}";
const BASE: &str = "{B0000000-0000-4000-8000-000000000001}";
const OTHER: &str = "{B0000000-0000-4000-8000-000000000002}";

fn list(masters: &[(u32, &str, &str, &str)]) -> SharedVec<Arc<Master>> {
    let made = |(id, name, unique, base): &(u32, &str, &str, &str)| {
        let text = |text: &str| (!text.is_empty()).then(|| Arc::from(text));
        let mut master = Master { id: *id, name_u: text(name), unique_id: text(unique), ..Master::default() };
        if !base.is_empty() {
            master.raw.push("BaseID", base);
        }
        Arc::new(master)
    };
    masters.iter().map(made).collect()
}

fn pairs(old: &[(u32, &str, &str, &str)], new: &[(u32, &str, &str, &str)]) -> Vec<Option<usize>> {
    let pairs = MasterPairs::of(&list(old), &list(new));
    let taken: Vec<bool> = (0..new.len()).map(|at| pairs.old_to_new.contains(&Some(at))).collect();
    assert_eq!(pairs.taken, taken);
    pairs.old_to_new
}

/// Catches the copy that a drop brought back beside the changed master, taken for the one it was: it has the `UniqueID` and the name.
#[test]
fn a_changed_master_is_paired_with_the_one_it_was() {
    let old = [(1, "Thing", RED, BASE)];
    assert_eq!(pairs(&old, &[(5, "Thing", RED, BASE), (1, "Part", GREEN, BASE)]), [Some(1)]);
    // The letter case of a `BaseID` says nothing.
    assert_eq!(pairs(&old, &[(5, "Thing", RED, BASE), (1, "Part", GREEN, &BASE.to_ascii_lowercase())]), [Some(1)]);
}

/// Another `BaseID` under the `ID` is another master, and with none the `ID` alone says nothing. Catches a pair by the number alone.
#[test]
fn the_unique_id_and_then_the_name_pair_what_the_id_does_not() {
    let new = [(1, "Disc", GREEN, OTHER), (5, "Box", RED, BASE)];
    assert_eq!(pairs(&[(1, "Thing", RED, BASE)], &new), [Some(1)], "by the `UniqueID`");
    assert_eq!(pairs(&[(1, "Box", "", "")], &new), [Some(1)], "by the name");
    assert_eq!(pairs(&[(1, "Thing", "", "")], &new), [None]);
    assert_eq!(pairs(&[(1, "Thing", "", " ")], &[(1, "Disc", "", " ")]), [None], "a blank `BaseID` is none");
}

/// The masters of [`list`], each with one shape, of the `ID` `shape`.
fn drawn(masters: &[(u32, &str, &str, &str)], shape: u32) -> SharedVec<Arc<Master>> {
    let held = list(masters);
    let with_shape = |master: &Arc<Master>| {
        let mut master = Master::clone(master);
        master.shapes.push(Arc::new(Shape::new(shape)));
        Arc::new(master)
    };
    held.iter().map(with_shape).collect()
}

/// A master with no `BaseID` that was renamed has another `UniqueID` too. Catches one that is told as removed and added, a pair by the number alone, and a pair by the shapes where a name says more.
#[test]
fn a_renamed_master_with_no_base_id_is_known_by_its_id_and_its_shapes() {
    let old = drawn(&[(1, "Thing", RED, ""), (2, "Box", "", "")], 5);
    let paired = |new: &[(u32, &str, &str, &str)], shape: u32| {
        let pairs = MasterPairs::of(&old, &drawn(new, shape));
        (pairs.old_to_new, pairs.taken)
    };
    let renamed = [(1, "Part", GREEN, "")];
    assert_eq!(paired(&renamed, 5), (vec![Some(0), None], vec![true]));
    assert_eq!(paired(&renamed, 6), (vec![None, None], vec![false]), "another shape");
    assert_eq!(paired(&[(1, "Box", GREEN, ""), (2, "Thing", "", "")], 5), (vec![Some(1), Some(0)], vec![true, true]), "by the name");
    assert_eq!(paired(&[(1, "Part", GREEN, BASE)], 5), (vec![None, None], vec![false]), "a `BaseID` that the older one has not");
}

/// Catches one master of the newer drawing that is the partner of two.
#[test]
fn each_master_is_in_one_pair() {
    let old = [(1, "Thing", RED, BASE), (2, "Thing", RED, BASE), (3, "Thing", "", "")];
    assert_eq!(pairs(&old, &[(2, "Thing", RED, BASE)]), [None, Some(0), None]);
    assert_eq!(pairs(&old, &[(7, "Thing", RED, BASE), (8, "Thing", RED, BASE), (9, "Thing", "", "")]), [Some(0), Some(1), Some(2)]);
    assert_eq!(pairs(&[], &[(1, "Thing", RED, BASE)]), []);
}
