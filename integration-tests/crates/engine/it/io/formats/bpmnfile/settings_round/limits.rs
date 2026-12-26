//! A file with as many settings as the limits take: what a drawing keeps of it, what a save writes, and how much work the reading is.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::Instant;

use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Drawing, ErrorKind, KEEP_LIMITS, MAX_FILE_BYTES, MAX_NODES};
use diacraft_doc::{Document, RawNode};
use serde_json::Value as Json;

use super::{drawing_of, exported, kept, settings_classes, whole};
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::settings::{element, keys, rows};

/// How many settings of the largest size all of them together have room for.
const FULL: usize = 8;

/// A file of one process that holds `inside`.
fn process_of(inside: &str) -> String {
    let start = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay">"#;
    format!(r#"{start}<process id="P">{inside}</process></definitions>"#)
}

/// The task `T<number>` with the element `setting` in its extension.
fn task(number: usize, setting: &str) -> String {
    format!(r#"<task id="T{number}"><extensionElements>{setting}</extensionElements></task>"#)
}

/// A setting of a mebibyte and `items` items: an element with empty ones in it, each with a name of six bytes, and a text of the digit `digit`. The first `chain` of them stand one inside the
/// next.
fn largest(digit: usize, items: usize, chain: usize) -> String {
    let children = items - 2;
    let text = digit.to_string().repeat(KEEP_LIMITS.bytes_each - 6 - 6 * children);
    let (open, close) = ("<acme:n>".repeat(chain), "</acme:n>".repeat(chain));
    format!("<acme:w>{open}{close}{}{text}</acme:w>", "<acme:c/>".repeat(children - chain))
}

/// Eight tasks with a setting each of its own, as large as one may be. Together they are as large as all may be, in bytes and in items. The first is as deep as one may be.
fn full() -> String {
    let (most, rest) = (KEEP_LIMITS.items_each, (KEEP_LIMITS.items - 4 * KEEP_LIMITS.items_each) / 4);
    (0..FULL).map(|at| task(at, &largest(at, if at < 4 { most } else { rest }, if at == 0 { KEEP_LIMITS.depth - 1 } else { 0 }))).collect()
}

/// The tasks `T0` to `T7`, with the long text of each as many letters as `lengths` says.
fn texts(lengths: [usize; FULL]) -> String {
    let tasks = lengths.iter().enumerate().map(|(at, length)| task(at, &format!("<acme:big>{}</acme:big>", "x".repeat(*length))));
    process_of(&tasks.collect::<String>())
}

/// `tasks` steps in a row, each step and each flow with a setting that no other has.
fn many(tasks: usize) -> String {
    let mut text = String::new();
    for at in 0..tasks {
        write!(text, r#"<task id="T{at}" acme:n="t{at}"/>"#).unwrap();
    }
    for at in 1..tasks {
        write!(text, r#"<sequenceFlow id="F{at}" sourceRef="T{}" targetRef="T{at}" acme:n="f{at}"/>"#, at - 1).unwrap();
    }
    process_of(&text)
}

/// What the attribute of each entry of `doc` says, for a drawing of [`many`].
fn said(doc: &Document) -> BTreeSet<String> {
    let entries = element(doc).into_iter().flat_map(|held| &held.children);
    let read = entries.filter_map(|node| if let RawNode::Element(entry) = node { Some(kept::read(entry)) } else { None });
    let attributes = read.flat_map(|settings| settings.parts).flat_map(|part| part.attributes);
    attributes.filter(|(name, _)| name == "acme:n").map(|(_, value)| value).collect()
}

/// Every value of [`many`].
fn wanted(tasks: usize) -> BTreeSet<String> {
    (0..tasks).map(|at| format!("t{at}")).chain((1..tasks).map(|at| format!("f{at}"))).collect()
}

/// How many tasks of `file` keep a setting, and of how many programs one is too large.
fn read(file: &str, allowance: usize) -> Result<(usize, u64), ErrorKind> {
    let Drawing { pages, notes, .. } = diacraft_bpmn::read(file.as_bytes(), allowance).map_err(|error| error.kind)?;
    let held = pages.iter().flat_map(|page| &page.nodes).filter(|node| !node.settings.parts.is_empty()).count();
    Ok((held, notes.get(class::SETTINGS_TOO_LARGE).map_or(0, |noted| noted.count)))
}

fn count(answer: &Json, word: &str) -> Option<u64> {
    settings_classes(answer).into_iter().find_map(|(said, count)| (said == word).then_some(count))
}

/// The memory that a reading asks for is counted before it is taken. The count is the work of the reading: 256 MiB are enough for a file at every limit, and with a quarter of that it is refused.
#[test]
fn a_file_at_every_limit_is_read_whole_and_the_next_setting_is_left_out() {
    let tasks = full();
    let file = process_of(&tasks);
    assert!(file.len() < MAX_FILE_BYTES, "{}", file.len());
    assert_eq!(read(&file, 1 << 28), Ok((FULL, 0)));
    assert_eq!(read(&file, 1 << 26), Err(ErrorKind::OutOfMemory));
    let more = process_of(&format!("{tasks}{}", task(FULL, "<acme:retry/>")));
    assert_eq!(read(&more, 1 << 28), Ok((FULL, 1)));
}

/// The tags of a setting count in the file and not in the drawing. So a drawing at every limit has one setting more than a file has room for.
#[test]
fn a_drawing_at_every_limit_is_written_up_to_the_limit_of_a_file() {
    let mut s = drawing_of(&process_of(&full()));
    assert_eq!((keys(doc(&s)).len(), rows(doc(&s)).len()), (FULL, FULL));
    let (file, answer) = exported(&mut s);
    assert_eq!((count(&answer, "written"), count(&answer, "left_out")), (Some(1), Some(1)));
    assert_eq!(file.matches("<acme:w>").count(), FULL - 1);
    assert!(file.len() < MAX_FILE_BYTES, "{}", file.len());
    let again = drawing_of(&file);
    let (mut was, is) = (kept::of(doc(&s)), kept::of(doc(&again)));
    was.remove(&format!("T{}", FULL - 1)).unwrap();
    kept::assert_same(&is, &was, "what the file has");
}

/// Each `<acme:big>` takes 21 bytes with its tags, and the root's declaration of the prefix 30.
#[test]
fn settings_that_fill_a_file_to_its_last_byte_are_written_and_a_byte_more_leaves_the_last_out() {
    let each = (KEEP_LIMITS.written - 30) / FULL - 21;
    let last = KEEP_LIMITS.written - 30 - 21 - 7 * (each + 21);
    let mut lengths = [each; FULL];
    lengths[FULL - 1] = last;
    let mut s = drawing_of(&texts(lengths));
    let file = whole(&mut s);
    assert_eq!(file.matches("<acme:big>").count(), FULL);
    let again = drawing_of(&file);
    kept::assert_same(&kept::of(doc(&again)), &kept::of(doc(&s)), "at the limit");

    lengths[FULL - 1] = last + 1;
    let mut s = drawing_of(&texts(lengths));
    assert_eq!(keys(doc(&s)).len(), 2, "seven tasks with one text, and the last");
    let (file, answer) = exported(&mut s);
    assert_eq!((count(&answer, "written"), count(&answer, "left_out")), (Some(1), Some(1)));
    assert_eq!(file.matches("<acme:big>").count(), FULL - 1);
}

/// Through a drawing: a setting at each limit of one is the same after a save, and one past it gives the shape no row and the drawing no entry.
#[test]
fn bpmnkeep_v10_a_setting_at_its_limit_goes_there_and_back_and_one_past_it_leaves_nothing() {
    let big = |letters: usize| format!("<acme:big>{}</acme:big>", "x".repeat(letters));
    let deep = |depth: usize| format!("{}{}", "<acme:n>".repeat(depth), "</acme:n>".repeat(depth));
    let wide = |items: usize| format!("<acme:n>{}</acme:n>", "<acme:c/>".repeat(items - 1));
    let cases = [
        (big(KEEP_LIMITS.bytes_each - 8), big(KEEP_LIMITS.bytes_each - 7)),
        (deep(KEEP_LIMITS.depth), deep(KEEP_LIMITS.depth + 1)),
        (wide(KEEP_LIMITS.items_each), wide(KEEP_LIMITS.items_each + 1)),
    ];
    for (at, past) in cases {
        let mut s = drawing_of(&process_of(&task(1, &at)));
        assert_eq!(rows(doc(&s)).len(), 1);
        let again = drawing_of(&whole(&mut s));
        kept::assert_same(&kept::of(doc(&again)), &kept::of(doc(&s)), "at the limit");

        let mut s = drawing_of(&process_of(&task(1, &past)));
        assert_eq!((rows(doc(&s)), keys(doc(&s))), (Vec::new(), Vec::new()));
        let (file, answer) = exported(&mut s);
        assert_eq!(settings_classes(&answer), []);
        assert!(!file.contains("acme"));
    }
}

#[test]
fn five_hundred_steps_and_their_flows_keep_a_setting_each() {
    const TASKS: usize = 500;
    let mut s = drawing_of(&many(TASKS));
    assert_eq!((keys(doc(&s)).len(), rows(doc(&s)).len()), (2 * TASKS - 1, 2 * TASKS - 1));
    assert!(said(doc(&s)) == wanted(TASKS));
    let again = drawing_of(&whole(&mut s));
    assert!(said(doc(&again)) == wanted(TASKS));
}

/// The peak resident memory of this process so far, as the system says it.
fn peak() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find_map(|line| line.strip_prefix("VmHWM:")).map_or_else(|| "unknown".to_owned(), |peak| peak.trim().to_owned())
}

/// Prints how long the drawing of `file` takes to open and to be exported, and the peak memory after each.
fn measured(name: &str, file: &str) {
    let start = Instant::now();
    let mut s = drawing_of(file);
    println!("{name}: {} bytes opened in {:?}, {} entries, peak {}", file.len(), start.elapsed(), keys(doc(&s)).len(), peak());
    let start = Instant::now();
    let (written, answer) = exported(&mut s);
    println!("{name}: {} bytes written in {:?}, {:?}, peak {}", written.len(), start.elapsed(), settings_classes(&answer), peak());
}

#[test]
#[ignore = "measures the time and the memory of a file at every limit of the settings, and prints them: run it alone, `-- --exact --ignored --nocapture --test-threads=1`"]
fn measured_a_file_at_every_limit() {
    measured("every limit", &process_of(&full()));
}

#[test]
#[ignore = "measures the time and the memory of as many steps and flows as a file may hold, each with a setting, and prints them: run it alone, `-- --exact --ignored --nocapture --test-threads=1`"]
fn measured_a_setting_on_every_step_and_flow() {
    measured("a setting each", &many(MAX_NODES));
}
