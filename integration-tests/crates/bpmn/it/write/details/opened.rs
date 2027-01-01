//! A file that is saved, opened by the reader and saved again: what the reader finds of the details goes back to the same places.

use std::collections::HashMap;

use diacraft_bpmn::Drawing;
use diacraft_bpmn::notes::class;

use super::law::{SEEDS, made};
use super::places::{commons, say_with_the_drawing, whole};
use super::vectors::first;
use super::*;

/// What the reader finds in the file `text`, of which it leaves no detail out.
fn opened(text: &str) -> Drawing {
    let drawing = diacraft_bpmn::read(text.as_bytes(), 1 << 28).unwrap();
    let left_out = drawing.notes.get(class::DETAILS_LEFT_OUT);
    assert!(left_out.is_none(), "{left_out:?}\n{text}");
    drawing
}

/// `file` with the entries of `drawing`, which was read from it: each shape, connector, pool and page has what the reader found for it, and nothing else has any.
fn with_entries_of(drawing: &Drawing, file: &File) -> File {
    let mut entries: HashMap<&str, &Settings> = HashMap::new();
    for page in &drawing.pages {
        entries.extend(page.nodes.iter().map(|node| (node.label.id.as_ref(), &node.settings)));
        entries.extend(page.links.iter().map(|link| (link.label.id.as_ref(), &link.settings)));
        for pool in &page.pools {
            entries.insert(&pool.label.id, &pool.settings);
            entries.extend(pool.lanes.iter().map(|lane| (lane.label.id.as_ref(), &lane.settings)));
        }
    }
    let ids: HashMap<Key, &str> = file.kept.iter().map(|(key, id)| (*key, id.as_ref())).collect();
    let mut found = file.clone();
    found.settings = Arc::new(drawing.settings.clone());
    found.roots.clone_from(&drawing.roots);
    assert_eq!(found.resources.len(), drawing.resources.len());
    for (resource, read) in found.resources.iter_mut().zip(&drawing.resources) {
        resource.settings = Arc::new(read.settings.clone());
    }
    assert_eq!(found.pages.len(), drawing.pages.len());
    for (page, read) in found.pages.iter_mut().zip(&drawing.pages) {
        page.settings = Arc::new(read.settings.clone());
    }
    for common in commons(&mut found) {
        let entry = ids.get(&common.key).and_then(|id| entries.get(id));
        common.settings = entry.map(|entry| Arc::new((*entry).clone())).unwrap_or_default();
    }
    say_with_the_drawing(&mut found);
    found
}

#[test]
fn a_file_that_was_opened_is_saved_as_it_was() {
    let file = first();
    let (text, told) = kept(&file);
    let drawing = opened(&text);
    assert_eq!(drawing.notes.get(class::DETAILS_KEPT).map(|noted| noted.count), Some(told.written));
    let (again, told_again) = kept(&with_entries_of(&drawing, &file));
    assert!(again == text, "{text}\n{again}");
    assert_eq!(told_again, told);
}

/// A detail that says nothing is none to the reader, so the second file may say less than the first. From then on nothing changes.
#[test]
fn every_detail_that_the_reader_finds_is_written_where_it_was() {
    let file = whole();
    let plain = root(&file);
    for seed in 0..SEEDS {
        let (full, _) = made(&plain, &file, seed);
        let (text, told) = kept(&with_entries_of(&opened(&kept(&full).0), &file));
        assert!(told.left_out.is_empty(), "seed {seed}: {told:?}\n{text}");
        let (again, told_again) = kept(&with_entries_of(&opened(&text), &file));
        assert!(again == text, "seed {seed}:\n{text}\n{again}");
        assert_eq!(told_again, told, "seed {seed}");
    }
}
