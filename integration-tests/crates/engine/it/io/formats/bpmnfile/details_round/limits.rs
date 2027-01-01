//! Files with as many technical details as the limits take: what the drawing keeps of one, what a save writes, and how much memory the reading asks for.

use diacraft_bpmn::notes::class;
use diacraft_bpmn::{ErrorKind, KEEP_LIMITS, MAX_FILE_BYTES};

use super::whole;
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::{left, noted, open, written};
use crate::io::formats::bpmnfile::settings::{keys, rows};
use crate::io::formats::bpmnfile::settings_round::{drawing_of, exported};
use crate::support::native_common::Dir;

/// How many details of the largest size all of them together have room for.
const FULL: usize = 8;

/// The most letters of a date, whose element counts too.
const MOST: usize = KEEP_LIMITS.bytes_each - 100;

/// A file whose root elements are `roots` and whose one process holds `inside`.
fn file_of(roots: &str, inside: &str) -> String {
    let start = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay">"#;
    format!(r#"{start}{roots}<process id="P">{inside}</process></definitions>"#)
}

/// The event `W<number>`, which waits until `date`.
fn waits(number: usize, date: &str) -> String {
    format!(
        r#"<intermediateCatchEvent id="W{number}" name="W{number}"><timerEventDefinition><timeDate>{date}</timeDate></timerEventDefinition></intermediateCatchEvent>"#
    )
}

/// The task `T<number>` with a setting of a mebibyte.
fn task(number: usize) -> String {
    let text = number.to_string().repeat(KEEP_LIMITS.bytes_each - "acme:big".len());
    format!(r#"<task id="T{number}"><extensionElements><acme:big>{text}</acme:big></extensionElements></task>"#)
}

/// What the opening of `file` left out of its details, by the names, and the number of the entries and of the rows that the drawing has.
fn opened(file: &str) -> (Option<(u64, Vec<String>)>, [usize; 2]) {
    let dir = Dir::new();
    let (s, told) = open(&dir, file);
    (noted(&told, "imported", "bpmn_details_left_out"), [keys(doc(&s)).len(), rows(doc(&s)).len()])
}

#[test]
fn bpmndet_v17_a_date_at_its_limit_goes_there_and_back_and_one_past_it_leaves_nothing() {
    let date = "9".repeat(MOST);
    let file = file_of("", &waits(1, &date));
    let mut s = drawing_of(&file);
    assert_eq!((keys(doc(&s)).len(), rows(doc(&s)).len()), (1, 1));
    let saved = whole(&mut s);
    assert!(saved.contains(&format!(">{date}<")), "the date is not in the file, which has {} bytes", saved.len());
    assert!(whole(&mut drawing_of(&saved)) == saved, "the second save is the first");

    let past = file_of("", &waits(1, &"9".repeat(KEEP_LIMITS.bytes_each)));
    assert_eq!(opened(&past), (Some((1, vec!["W1: timeDate".to_owned()])), [0, 0]));
    let (saved, answer) = exported(&mut drawing_of(&past));
    assert!(!saved.contains("timeDate"));
    assert_eq!((written(&answer), left(&answer)), (0, None));
}

/// The settings and the details have one sum, in the file that is read, in the drawing and in the file that is written.
#[test]
fn bpmndet_v17_a_date_after_as_many_settings_as_may_be_is_left_out_and_said() {
    let tasks = |count: usize| (0..count).map(task).collect::<String>();
    let full = file_of("", &(tasks(FULL) + &waits(1, "2027-03-01")));
    assert_eq!(opened(&full), (Some((1, vec!["W1: timeDate".to_owned()])), [FULL, FULL]));
    let less = file_of("", &(tasks(FULL - 1) + &waits(1, "2027-03-01")));
    assert_eq!(opened(&less), (None, [FULL, FULL]));
    assert!(whole(&mut drawing_of(&less)).contains(">2027-03-01<"));
}

#[test]
fn bpmndet_v17_a_hundred_tasks_that_name_the_operations_of_one_interface_have_it_once() {
    let operation = |at: usize| format!(r#"<operation id="O{at}" name="o{at}"><inMessageRef>Msg</inMessageRef></operation>"#);
    let operations: String = (0..100).map(operation).collect();
    let tasks: String = (0..100).map(|at| format!(r#"<serviceTask id="T{at}" operationRef="O{at}"/>"#)).collect();
    let roots = format!(r#"<message id="Msg" name="m"/><interface id="If" name="i">{operations}</interface>"#);
    let mut s = drawing_of(&file_of(&roots, &tasks));
    assert_eq!((keys(doc(&s)).len(), rows(doc(&s)).len()), (102, 100));
    let saved = whole(&mut s);
    assert_eq!(["<bpmn:message ", "<bpmn:interface ", " operationRef="].map(|word| saved.matches(word).count()), [1, 1, 100]);
    assert!(whole(&mut drawing_of(&saved)) == saved, "the second save is the first");
}

/// How many details a reading of `file` that may take `allowance` bytes keeps, and how many it leaves out.
fn read(file: &str, allowance: usize) -> Result<(u64, u64), ErrorKind> {
    let drawing = diacraft_bpmn::read(file.as_bytes(), allowance).map_err(|error| error.kind)?;
    let count = |class: &str| drawing.notes.get(class).map_or(0, |noted| noted.count);
    Ok((count(class::DETAILS_KEPT), count(class::DETAILS_LEFT_OUT)))
}

/// The memory that a reading asks for is counted before it is taken: 256 MiB are enough for a file whose details are at every limit, and with a sixteenth of that it is refused.
#[test]
fn a_file_with_details_at_every_limit_is_read_whole_and_one_more_is_left_out() {
    let dates: String = (0..FULL).map(|at| waits(at, &at.to_string().repeat(MOST))).collect();
    let file = file_of("", &dates);
    assert!(file.len() < MAX_FILE_BYTES, "{}", file.len());
    assert_eq!(read(&file, 1 << 28), Ok((8, 0)));
    assert_eq!(read(&file, 1 << 24), Err(ErrorKind::OutOfMemory));
    let more = file_of("", &(dates + &waits(FULL, &"8".repeat(MOST))));
    assert_eq!(read(&more, 1 << 28), Ok((8, 1)));
}

/// The tags of a detail count in the file and not in the drawing. So a drawing at every limit has one date more than a file has room for, and the summary names it.
#[test]
fn a_drawing_with_details_at_every_limit_is_written_up_to_the_limit_of_a_file() {
    // Seven dates of the largest size, and one that fills the drawing to its last hundred bytes.
    let last = KEEP_LIMITS.bytes - (FULL - 1) * (MOST + 100) - 100;
    let dates: String = (0..FULL).map(|at| waits(at, &at.to_string().repeat(if at + 1 < FULL { MOST } else { last }))).collect();
    let mut s = drawing_of(&file_of("", &dates));
    assert_eq!((keys(doc(&s)).len(), rows(doc(&s)).len()), (FULL, FULL));
    let (file, answer) = exported(&mut s);
    assert!(file.len() < MAX_FILE_BYTES, "{}", file.len());
    let found = file.matches("<bpmn:timeDate").count();
    match left(&answer) {
        None => assert_eq!(found, FULL),
        Some((count, names)) => assert_eq!((count, names, found), (1, vec![format!("W{}", FULL - 1)], FULL - 1)),
    }
}
