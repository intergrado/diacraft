//! What holds for a file whose things have settings of other programs: it says the same of the model as the file without them, and a reading tells of every program that has some in it.

use std::collections::HashMap;

use diacraft_bpmn::model::Page;
use diacraft_bpmn::notes::{Noted, class};
use diacraft_bpmn::write::Written;
use diacraft_bpmn::{Drawing, ErrorKind, MAX_FILE_BYTES, read};

use super::super::{ROOM, check_drawing, check_kept};
use super::entries::SECRET;

/// The classes of notes that a setting or a detail has a part in. An id that one names is a technical detail that is kept for it, and so is a documentation that no shape has a row for.
const THEIRS: [&str; 8] = [
    class::SETTINGS_KEPT,
    class::SETTINGS_TOO_LARGE,
    class::SETTINGS_NAMES,
    class::EXTENSION_IGNORED,
    class::DETAILS_KEPT,
    class::DETAILS_LEFT_OUT,
    class::NOT_CARRIED,
    class::REFERENCE_UNRESOLVED,
];

/// The law for `written`, a file with settings. `plain` is the same file without them, and `without` the drawing of that.
pub(super) fn check(written: &Written, plain: &Written, mut without: Drawing) {
    assert!(written.bytes.len() <= MAX_FILE_BYTES);
    let text = || String::from_utf8_lossy(&written.bytes);
    let mut drawing = match read(&written.bytes, ROOM) {
        Ok(drawing) => drawing,
        // Many shapes may stand for one element of the file, and each has a copy of the settings on that.
        Err(error) if error.kind == ErrorKind::OutOfMemory && written.bytes.len() > plain.bytes.len() => return,
        Err(error) => panic!("{error}\n{}", text()),
    };
    check_drawing(&drawing);
    check_kept(&mut drawing);
    check_kept(&mut without);
    only_drawn(&mut drawing);
    only_drawn(&mut without);
    assert!(drawing.resources == without.resources, "what is kept beside the drawing is read as a resource\n{}", text());
    assert!(drawing.pages == without.pages, "what is kept beside the drawing is read as a part of it: {}\n{}", differing(&drawing, &without), text());
    assert!(
        others(&drawing) == others(&without),
        "what is kept changes what is told of the model: {:?} and not {:?}\n{}",
        others(&drawing),
        others(&without),
        text()
    );

    let count = |drawing: &Drawing, class: &str| drawing.notes.get(class).map_or(0, |noted| noted.count);
    let told = |class: &str| count(&drawing, class);
    // A detail may name something in another file, by a prefix, and a reading that looks for it tells that it is not here.
    let named = |start: &str| {
        let words = text().split(start).skip(1).filter_map(|rest| rest.split(['"', '<']).next()).filter(|word| word.contains(':')).count();
        u64::try_from(words).unwrap_or(u64::MAX)
    };
    let into_others = ["Ref=\"", "Ref>", "calledElement=\""].map(named).into_iter().fold(0, u64::saturating_add);
    let missed = told(class::REFERENCE_UNRESOLVED).saturating_sub(count(&without, class::REFERENCE_UNRESOLVED));
    assert!(missed <= into_others, "a detail names what is not in the file\n{}", text());
    assert!(told(class::SETTINGS_TOO_LARGE) == 0, "a setting that is written is too large to be read\n{}", text());
    let programs = written.settings.namespaces.len() as u64;
    assert!(told(class::SETTINGS_KEPT) + told(class::EXTENSION_IGNORED) >= programs, "a program of {programs} is not told of\n{}", text());
    assert!(!drawing.notes.iter().any(|(_, noted)| noted.cases.iter().any(|case| case.contains(SECRET))), "a note says what a setting says");
}

/// Leaves out of `drawing` what a detail may say in the place of the drawing: the notes of anything, the name of a process, and whether that is public. The writer writes each that it is given, for
/// whoever gives it has compared it with the drawing. The numbers that things have in the file are told from the first thing on, as a detail may be an element of its own.
fn only_drawn(drawing: &mut Drawing) {
    let (mut nodes, mut flows) = (HashMap::new(), HashMap::new());
    let mut anew = |number: &mut usize, is_flow: bool| {
        let numbers = if is_flow { &mut flows } else { &mut nodes };
        let next = numbers.len();
        *number = *numbers.entry(*number).or_insert(next);
    };
    for page in &mut drawing.pages {
        page.documentation = "".into();
        page.pools.iter_mut().for_each(|pool| (pool.process_name, pool.is_public, pool.label.documentation) = ("".into(), None, "".into()));
        page.pools.iter_mut().flat_map(|pool| &mut pool.lanes).for_each(|lane| lane.label.documentation = "".into());
        for node in &mut page.nodes {
            node.label.documentation = "".into();
            anew(&mut node.number, false);
        }
        for link in &mut page.links {
            link.label.documentation = "".into();
            link.envelope.iter_mut().for_each(|envelope| envelope.label.documentation = "".into());
            link.number.iter_mut().for_each(|number| anew(number, true));
        }
        page.plane_element.iter_mut().for_each(|number| anew(number, false));
    }
}

/// The first thing on the pages of `drawing` that is another without what is kept, and what it is there.
fn differing(drawing: &Drawing, without: &Drawing) -> String {
    for (page, plain) in drawing.pages.iter().zip(&without.pages) {
        let nodes = page.nodes.iter().zip(&plain.nodes).find(|(one, other)| one != other).map(|(one, other)| format!("{one:?}\nand not {other:?}"));
        let links = page.links.iter().zip(&plain.links).find(|(one, other)| one != other).map(|(one, other)| format!("{one:?}\nand not {other:?}"));
        if let Some(found) = nodes.or(links) {
            return found;
        }
        if page != plain {
            let says = |page: &Page| format!("{:?} {:?} {:?} {:?}", page.name, page.ids, page.documentation, page.pools);
            return format!("{}\nand not {}", says(page), says(plain));
        }
    }
    "a page".to_owned()
}

/// What the reading of `drawing` told, without what settings have a part in.
fn others(drawing: &Drawing) -> Vec<(&'static str, &Noted)> {
    drawing.notes.iter().filter(|(class, _)| !THEIRS.contains(class)).collect()
}
