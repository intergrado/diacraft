//! The law of the writer for any bytes, which stand for a file of plain values ([`file`]): it is refused in words, or its text is one that the reader takes with as much in it. The settings of
//! other programs and the technical details that its things have change nothing of that ([`settings`]).

mod breaks;
mod bytes;
mod details;
mod entries;
mod holders;
mod recipe;
mod settings;

use std::collections::{HashMap, HashSet};

use diacraft_bpmn::notes::class;
use diacraft_bpmn::write::model::{File, Key};
use diacraft_bpmn::write::{Ids, Refusal, write};
use diacraft_bpmn::{Drawing, MAX_FILE_BYTES, read};

use super::{REFUSAL_CHARS, ROOM, check_drawing};

/// What the reader tells of no file in which nothing was broken: something of it was not found, or was not drawn.
const NEVER_TOLD: [&str; 8] = [
    class::NOT_DEPICTED,
    class::DI_UNRESOLVED,
    class::DEPICTED_TWICE,
    class::DIAGRAMS_DROPPED,
    class::BOUNDARY_UNATTACHED,
    class::LANE_SETS_EXTRA,
    class::REFERENCE_UNRESOLVED,
    class::ELEMENT_UNSUPPORTED,
];

/// How much a page shows.
#[derive(Debug, PartialEq, Eq)]
struct Shown {
    /// The shapes that are no pool and no lane.
    shapes: usize,
    flows: usize,
    pools: usize,
    /// A pool without a lane has one that says nothing.
    lanes: usize,
}

/// The file that `data` stands for, and whether nothing in it was broken on purpose. The first byte says how many things are, each of the three bytes after it that are its own, and how many
/// entries with settings and details the file has, up to seven, and how many root elements, up to three. Each of those, the entries first, has a byte that says how many bytes are its own, and
/// those bytes. `None` when the rest are too few for a page.
pub fn file(data: &[u8]) -> Option<(File, bool)> {
    let (first, rest) = data.split_first()?;
    let (broken, mut rest) = rest.split_at_checked(usize::from(first % 4).checked_mul(3)?)?;
    let mut given = Vec::new();
    let entries = usize::from(first / 4 % 8);
    for _ in 0..entries.saturating_add(usize::from(first / 32 % 4)) {
        let (length, after) = rest.split_first()?;
        let (entry, after) = after.split_at_checked(usize::from(*length))?;
        given.push(entry);
        rest = after;
    }
    let mut file = recipe::made(rest)?;
    let (entries, roots) = given.split_at_checked(entries)?;
    entries::give_roots(&mut file, roots);
    // One setting at a limit is enough, so that all of them together stay inside theirs.
    entries.iter().enumerate().for_each(|(at, entry)| entries::give(&mut file, entry, at == 0));
    for one in broken.as_chunks::<3>().0 {
        breaks::one(&mut file, *one);
    }
    Some((file, broken.is_empty()))
}

/// The law of the target `bpmn_write` over `data`.
pub fn exercise(data: &[u8]) {
    let Some((file, is_whole)) = file(data) else { return };
    let ids = Ids::of(&file);
    let written = write(&file, &ids, None);
    assert!(written == write(&file, &ids, None), "one file is written the same twice");
    match (written, write(&holders::without_settings(&file), &ids, None)) {
        (Ok(written), Ok(plain)) => {
            let without = check(&file, &plain.bytes, is_whole);
            settings::check(&written, &plain, without);
        }
        (Err(refusal), Err(_)) => {
            let words = refusal.to_string();
            assert!((1..=REFUSAL_CHARS).contains(&words.chars().count()) && !words.contains(entries::SECRET), "{words}");
            assert!(!is_whole || matches!(refusal, Refusal::Limit(_)), "{words}");
        }
        (Ok(_), Err(refusal)) | (Err(refusal), Ok(_)) => panic!("what a file keeps beside the drawing says whether it is written: {refusal}"),
    }
}

/// What holds for `bytes`, the text of `file` without its settings: the reader takes it, no id stands in it twice, and the pages show the shapes of the file. When nothing in the file was
/// broken they show all of it, and the reader misses nothing. → what is read.
fn check(file: &File, bytes: &[u8], is_whole: bool) -> Drawing {
    assert!(bytes.len() <= MAX_FILE_BYTES);
    let text = || String::from_utf8_lossy(bytes);
    let drawing = read(bytes, ROOM).unwrap_or_else(|error| panic!("{error}\n{}", text()));
    check_drawing(&drawing);
    let told = |class: &&str| drawing.notes.get(class).is_some();
    assert!(!told(&class::ID_REPEATED), "an id stands twice\n{}", text());
    let (asked, found) = (asked(file), found(&drawing));
    if is_whole {
        assert!(asked == found, "{asked:?} is read as {found:?}\n{}", text());
        let told: Vec<&str> = NEVER_TOLD.into_iter().filter(told).collect();
        assert!(told.is_empty(), "{told:?}\n{}", text());
    } else {
        let is_kept = |(asked, found): (&Shown, &Shown)| asked.shapes == found.shapes && asked.flows >= found.flows;
        assert!(asked.len() == found.len() && asked.iter().zip(&found).all(is_kept), "{asked:?} is read as {found:?}\n{}", text());
    }
    drawing
}

/// How much each page of `file` is to show.
fn asked(file: &File) -> Vec<Shown> {
    let lanes_of = |process: &diacraft_bpmn::write::model::Process| process.content.lanes.iter().flat_map(|set| &set.lanes).count();
    let processes = file.pages.iter().flat_map(|page| &page.processes);
    let lanes: HashMap<Key, usize> = processes.clone().map(|process| (process.common.key, lanes_of(process))).collect();
    let pools = file.pages.iter().filter_map(|page| page.collaboration.as_ref()).flat_map(|collaboration| &collaboration.participants);
    let pools: HashMap<Key, usize> =
        pools.map(|pool| (pool.common.key, pool.process.and_then(|process| lanes.get(&process)).copied().unwrap_or_default().max(1))).collect();
    let lanes: HashSet<Key> = processes.flat_map(|process| &process.content.lanes).flat_map(|set| &set.lanes).map(|lane| lane.common.key).collect();
    let of_page = |page: &diacraft_bpmn::write::model::Page| {
        let shapes = || page.diagram.shapes.iter().map(|shape| shape.of);
        Shown {
            shapes: shapes().filter(|key| !pools.contains_key(key) && !lanes.contains(key)).count(),
            flows: page.diagram.edges.len(),
            pools: shapes().filter(|key| pools.contains_key(key)).count(),
            lanes: shapes().filter_map(|key| pools.get(&key)).sum(),
        }
    };
    file.pages.iter().map(of_page).collect()
}

/// How much each page of `drawing` shows.
fn found(drawing: &Drawing) -> Vec<Shown> {
    let of_page = |page: &diacraft_bpmn::model::Page| Shown {
        shapes: page.nodes.len(),
        flows: page.links.len(),
        pools: page.pools.len(),
        lanes: page.pools.iter().map(|pool| pool.lanes.len()).sum(),
    };
    drawing.pages.iter().map(of_page).collect()
}
