//! The table of the masters that stay sharp: every line speaks of masters that there are, and a master is found by its stencil and its name.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::stencil::all_masters;

/// The ids that the table was written from: the masters that a theme would round, and those that have sharp corners without it.
const LISTS: [&str; 2] = [include_str!("sharp-corners.txt"), include_str!("sharp-too.txt")];

/// The masters of the catalogue by the stencil that their ids name.
fn by_stencil() -> BTreeMap<&'static str, Vec<&'static str>> {
    let mut found: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for spec in all_masters() {
        let (stencil, name) = spec.id.split_once('.').unwrap_or((NONE, spec.id));
        found.entry(stencil).or_default().push(name);
    }
    found
}

#[test]
fn every_line_names_a_stencil_and_masters_that_there_are_in_order_and_once() {
    let known = by_stencil();
    let mut last = "";
    for line in MASTERS.lines().filter(|line| !line.starts_with('#')) {
        let mut columns = line.split('\t');
        let (stencil, how, names) = (columns.next().unwrap(), columns.next().unwrap(), columns.next().unwrap_or_default());
        assert!(last < stencil, "{stencil} after {last}");
        last = stencil;
        let there = known.get(stencil).unwrap_or_else(|| panic!("no stencil {stencil}"));
        let names: Vec<&str> = names.split_whitespace().collect();
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]), "{stencil}: the names are in order and each once");
        for named in &names {
            let least = if named.ends_with('*') { 2 } else { 1 };
            assert!(
                there.iter().filter(|name| is_named(name, named)).count() >= least,
                "{stencil}: {named} names no master of it, or one alone by its beginning"
            );
        }
        assert!(how == "*" || (how == "+" && !names.is_empty()), "{stencil}: {how:?} with {} names", names.len());
    }
}

#[test]
fn the_table_read_back_gives_the_ids_that_it_was_written_from_and_no_other() {
    let listed: BTreeSet<&str> = LISTS.iter().flat_map(|list| list.lines()).filter(|id| !id.is_empty()).collect();
    let kept: BTreeSet<&str> = all_masters().map(|spec| spec.id).filter(|id| stays_sharp(id)).collect();
    let (missing, more): (Vec<_>, Vec<_>) = (listed.difference(&kept).collect(), kept.difference(&listed).collect());
    assert!(missing.is_empty() && more.is_empty(), "not kept: {missing:?}, kept and not listed: {more:?}");
    // The browser's module carries it.
    assert!(MASTERS.len() < 10_000, "{} bytes", MASTERS.len());
}

#[test]
fn a_master_is_told_by_its_stencil_and_its_name() {
    for id in ["title-blocks.frame", "wireframe-common-icons.document", "ee-qualifying-symbols.3-phase-delta-2", "cone"] {
        assert!(stays_sharp(id), "{id}");
    }
    for id in
        ["rectangle", "title-blocks", "no-stencil.frame", "uml-class.package", "ee-semiconductors.diode", "bpmn.task", "", ".", "title-blocks\t*"]
    {
        assert!(!stays_sharp(id), "{id:?}");
    }
}
