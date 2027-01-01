//! No two built-in masters of one stencil draw the same, but those `same_look/alike.tsv` names with the reason they may, and those it names as still to be drawn anew.
//!
//! Every listed master of every stencil, the hidden ones too, is dropped on a metric Blank Drawing, as `drop_sizes` drops it, and **what the drop made is read**: the shown `Geometry` of its shapes and their members with places as
//! shares of the box of the master's own shape (of its length where it has no height), the line ends, the custom patterns and the sections that fill or draw a line. Two masters of one stencil are drawn alike
//! when those places match to 0.01 of the box, or when they are written the same: the same rows with the same formulas and the cells these read, however the size changes the shares. Size, turn, text,
//! colors and weight are not compared. The test fails on a group the list does not name, and on a row whose shapes no longer look alike.
//!
//! `same_look/facts.tsv` holds, for each shape to be drawn anew, what a new drawing keeps: its size, the places of its connection points, and a hash of its data rows, menu rows, locks, handles and text block.

mod appliances_and_cabinets;
mod dimension_forms;
mod dimension_levels;
mod dimension_sets;
mod dimensions;
mod drawing;
mod drawn_files;
mod evidence;
mod facts;
mod home;
mod list;
mod office_classic;
mod outdoor_and_map;
mod reader;
mod scene_and_classic;
mod shell_and_office;
mod shop_and_security;
mod site;
mod valves_marks_and_chart;
mod written;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, Owner, Resolver, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, StencilSpec, builtin_stencil, ensure_master, find_master_in, stencils};
use serde_json::json;

use super::drop_sizes::{self, Page, Put};
use crate::support::native_common::PINNED;
use drawing::Drawing;
use facts::Facts;
pub(crate) use list::AlikeList;
use reader::Reader;

macro_rules! shards {
    ($($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_shard($n);
            }
        )*
    };
}

shards!(same_look_0 => 0, same_look_1 => 1, same_look_2 => 2, same_look_3 => 3, same_look_4 => 4, same_look_5 => 5, same_look_6 => 6, same_look_7 => 7);

const ALIKE: &str = include_str!("same_look/alike.tsv");
const FACTS: &str = include_str!("same_look/facts.tsv");

/// The tests that share the stencils, so that they run beside each other: the stencils are dealt out to them in turn.
const SHARDS: usize = 8;

/// The lines of `facts.tsv`, by stencil and master.
pub(crate) type FactLines = BTreeMap<(String, String), String>;

/// The lines of `facts.tsv`, each once, in order.
fn fact_lines() -> FactLines {
    let mut lines = FactLines::new();
    let mut last = None;
    for line in FACTS.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let columns: Vec<&str> = line.split('\t').collect();
        let [stencil, master, _, _, _, _] = columns.as_slice() else { panic!("a facts line has six columns: {line:?}") };
        let key = ((*stencil).to_owned(), (*master).to_owned());
        assert!(last.as_ref().is_none_or(|before| before < &key), "facts.tsv is sorted by stencil and master, each once: {line:?}");
        last = Some(key.clone());
        lines.insert(key, line.to_owned());
    }
    lines
}

/// The drawing that holds what `master` of `stencil` draws, and the shapes that draw it, the master's own first: the shapes a drop made. Where a drop by the master's id makes another master's shapes (the
/// id is that one's alias) or no shape at all (a report master runs its report), they are the shapes of the drawing's copy of the master.
fn made(s: &mut Session, stencil: &StencilSpec, master: &'static MasterSpec) -> Result<(Document, Vec<ShapeRef>), String> {
    if find_master_in(stencil, master.id).is_some_and(|named| named.id == master.id) {
        match drop_sizes::put(s, stencil.id, master.id) {
            Ok(put) => return dropped(s, &put),
            Err(why) if why.contains("names no shape") => {}
            Err(why) => return Err(why),
        }
    }
    let mut doc = s.document().ok_or("no drawing")?.clone();
    let copy = ensure_master(&mut doc, master).map_err(|e| format!("{} cannot be copied into a drawing: {e:?}", master.id))?;
    let shapes = tops(&doc, Owner::Master(copy), |_| true)?;
    Ok((doc, shapes))
}

/// The shapes that a drop of the master `id` of the stencil `stencil` makes in the drawing of `s`, the one it names first.
fn made_by_drop(s: &mut Session, stencil: &str, id: &str) -> Result<Vec<ShapeRef>, String> {
    let put = drop_sizes::put(s, stencil, id)?;
    Ok(dropped(s, &put)?.1)
}

/// The shapes a drop put into the drawing of `s`, the one it names first. A fill pattern tile refuses a drop: its shapes are those of the drawing's copy of its master.
fn dropped(s: &Session, put: &Put) -> Result<(Document, Vec<ShapeRef>), String> {
    let doc = s.document().ok_or("the drop left no drawing")?.clone();
    let owner = put.at.owner;
    let others = tops(&doc, owner, |id| matches!(owner, Owner::Master(_)) || !put.before.contains(&id))?;
    let shapes = std::iter::once(put.at.clone()).chain(others.into_iter().filter(|at| *at != put.at)).collect();
    Ok((doc, shapes))
}

/// The top-level shapes of `owner` whose ids `new` takes.
fn tops(doc: &Document, owner: Owner, new: impl Fn(u32) -> bool) -> Result<Vec<ShapeRef>, String> {
    let shapes = Resolver::new(doc).shapes(owner).ok_or("the shapes are not found")?;
    Ok(shapes
        .iter()
        .enumerate()
        .filter(|(_, shape)| !shape.del && new(shape.id))
        .filter_map(|(at, _)| u32::try_from(at).ok().map(|at| ShapeRef::top(owner, at)))
        .collect())
}

/// What the drop of each listed master of `stencil` draws, and what is wrong with the facts of those that `facts` or `list` holds.
fn look(stencil: &StencilSpec, list: &AlikeList, facts: &FactLines) -> (Vec<(String, Drawing)>, Vec<String>) {
    let to_draw = list.to_draw(stencil.id);
    let mut drawings = Vec::new();
    let mut wrong = Vec::new();
    // One drawing for the stencil, taken back to its empty page after every master, so each drops on an empty page.
    let mut s = drop_sizes::blank(Page::Metric);
    // A timeline's shapes hold today's date in their data and text, which `facts.tsv` keeps a hash of.
    s.pin_clock(Some(PINNED));
    for master in stencil.listed() {
        match made(&mut s, stencil, master) {
            Ok((doc, shapes)) => {
                let doc = &doc;
                drawings.push((master.id.to_owned(), Reader::new(doc, &shapes).drawing()));
                let kept = facts.get(&(stencil.id.to_owned(), master.id.to_owned()));
                if let Some(at) = shapes.first().filter(|_| kept.is_some() || to_draw.contains(master.id)) {
                    wrong.extend(fact_difference(&Facts::read(doc, at), stencil.id, master.id, kept));
                }
            }
            Err(why) => wrong.push(format!("{}: {why}", stencil.id)),
        }
        while s.history().is_some_and(|h| h.undo_len() > 0) {
            s.execute("edit.undo", &json!({})).unwrap_or_else(|e| panic!("edit.undo after {}: {e}", master.id));
        }
    }
    (drawings, wrong)
}

/// What differs between the facts read and the line `facts.tsv` keeps for the master, with the words behind the hash.
fn fact_difference(read: &Facts, stencil: &str, master: &str, kept: Option<&String>) -> Option<String> {
    let line = read.line(stencil, master);
    match kept {
        Some(kept) if *kept == line => None,
        Some(kept) => Some(format!("{stencil}: facts changed.\n  kept: {kept}\n  now:  {line}\n  words:\n{}", read.words())),
        None => Some(format!("{stencil}: no facts line for a shape to draw:\nFACTS\t{line}")),
    }
}

/// The groups of two masters or more that are drawn alike: two masters are in one group when a chain of alike drawings links them.
fn groups(drawings: &[(String, Drawing)]) -> Vec<BTreeSet<String>> {
    let mut group_of: Vec<usize> = (0..drawings.len()).collect();
    for (i, (_, one)) in drawings.iter().enumerate() {
        for (j, (_, other)) in drawings.iter().enumerate().skip(i + 1) {
            let (Some(&a), Some(&b)) = (group_of.get(i), group_of.get(j)) else { continue };
            if a != b && one.alike(other) {
                for held in group_of.iter_mut().filter(|held| **held == b) {
                    *held = a;
                }
            }
        }
    }
    let mut held: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    for ((id, _), group) in drawings.iter().zip(group_of) {
        held.entry(group).or_default().insert(id.clone());
    }
    held.into_values().filter(|group| group.len() > 1).collect()
}

/// What is wrong with one stencil: the differences between `list` and what is drawn alike, and between `facts` and its shapes.
pub(crate) fn check_stencil(stencil: &StencilSpec, list: &AlikeList, facts: &FactLines) -> Vec<String> {
    let (drawings, mut wrong) = look(stencil, list, facts);
    wrong.extend(list.differences(stencil.id, &groups(&drawings)));
    wrong
}

/// The stencils dealt to shard `shard`.
fn check_shard(shard: usize) {
    let list = AlikeList::parse(ALIKE);
    let facts = fact_lines();
    let wrong: Vec<String> =
        stencils().iter().enumerate().filter(|(i, _)| i % SHARDS == shard).flat_map(|(_, s)| check_stencil(s, &list, &facts)).collect();
    assert!(wrong.is_empty(), "{} findings:\n{}", wrong.len(), wrong.join("\n"));
}

/// The list and the facts are read as they are meant: every row names masters its stencil lists, and the catalogue is there to be read.
#[test]
fn the_list_and_the_facts_name_masters_of_their_stencils() {
    let list = AlikeList::parse(ALIKE);
    let listed = |stencil: &str| -> BTreeSet<&str> {
        let spec = builtin_stencil(stencil).unwrap_or_else(|| panic!("no stencil {stencil}"));
        spec.listed().map(|m| m.id).collect()
    };
    for (stencil, rows) in list.stencils() {
        let shown = listed(stencil);
        for master in rows.iter().flat_map(|r| &r.masters) {
            assert!(shown.contains(master.as_str()), "{stencil} lists no master {master}");
        }
    }
    for (stencil, master) in fact_lines().keys() {
        assert!(listed(stencil).contains(master.as_str()), "{stencil} lists no master {master}");
    }
    let masters: usize = stencils().iter().map(|s| s.listed().filter(|m| !m.is_hidden()).count()).sum();
    assert!(stencils().len() > 200 && masters > 5_000, "the catalogue: {} stencils, {masters} masters", stencils().len());
}
