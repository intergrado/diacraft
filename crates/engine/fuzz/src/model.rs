//! The law of the `model_open` target, which the engine's tests include (`integration-tests/crates/engine/it/io/formats/bpmnfile/bpmn_fuzzed.rs`):
//! the first bytes of a file called as a BPMN model or an XPDL package is, which say how much of it may be read, the same bytes opened as one, and what opened written as a BPMN file, with the
//! settings of other programs and the technical details that it keeps and without them. No file is read.

use std::sync::Arc;

use diacraft_engine::bpmnfile;
use diacraft_engine::bpmnfile::write::seams::file_of;
use diacraft_engine::doc::{Document, Text};
use diacraft_engine::import::{Imported, file_limit, probe_length};

const FORMATS: [Format; 2] = [
    Format {
        name: "model.bpmn",
        before: br#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">"#,
        after: b"</process></definitions>",
        read: bpmnfile::read_unattended,
    },
    Format {
        name: "model.xpdl",
        before: br#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2"><WorkflowProcesses><WorkflowProcess Id="p">"#,
        after: b"</WorkflowProcess></WorkflowProcesses></Package>",
        read: bpmnfile::xpdl::read_unattended,
    },
];

/// A format of process models.
struct Format {
    /// What its file is called.
    name: &'static str,
    /// What stands before and after the content of a process, in a file that holds one.
    before: &'static [u8],
    after: &'static [u8],
    read: Read,
}

/// How the bytes of a file of a name are read: `None` when they are not looked at.
type Read = fn(&[u8], &str) -> Result<Option<(Document, Imported)>, String>;

/// The child of DiaCraft's data that holds the settings of other programs and the technical details of the standard.
const SETTINGS: &str = "bpmn_settings";

/// What a page shows.
#[derive(PartialEq)]
struct Shown {
    shapes: Vec<(u32, Option<Arc<Text>>)>,
    glue: Vec<(u32, u32)>,
}

/// The law over `input`. Its first byte says how large the file claims to be, in MiB; the lowest bit, whether the rest is the whole file or what
/// stands in a process; the next bit, whether the file is a BPMN model or an XPDL package.
pub fn model_open(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    let [bpmn, xpdl] = &FORMATS;
    let format = if first & 2 == 0 { bpmn } else { xpdl };
    probe(format, u64::from(*first) << 20, rest);
    if first.is_multiple_of(2) {
        open(format, rest);
    } else {
        open(format, &[format.before, rest, format.after].concat());
    }
}

/// However the file starts, it may hold at least what its reader takes, and the look at it is short.
fn probe(format: &Format, size: u64, start: &[u8]) {
    let Some(most) = file_limit(format.name, b"") else { panic!("a model's name tells its reader") };
    let length = probe_length(format.name, size);
    assert!(length <= 64 * 1024 && (length == 0) == (size <= most));
    let head = start.get(..length).unwrap_or(start);
    assert!(file_limit(format.name, head).is_none_or(|limit| limit >= most));
}

/// The file is refused in words, or is a drawing whose every connector is glued to shapes it holds.
fn open(format: &Format, bytes: &[u8]) {
    match (format.read)(bytes, format.name) {
        Ok(Some((doc, imported))) => {
            assert!(doc.validate().is_ok(), "a drawing that breaks the model");
            for page in doc.pages.iter() {
                let ids: std::collections::HashSet<u32> = page.shapes.iter().map(|shape| shape.id).collect();
                assert_eq!(ids.len(), page.shapes.len(), "two shapes of one id");
                assert!(
                    page.connects.iter().all(|glue| ids.contains(&glue.from_sheet) && ids.contains(&glue.to_sheet)),
                    "glue to a shape that is not there"
                );
            }
            assert!(diacraft_engine::import::what_changed(&imported).iter().all(|said| !said.is_empty()));
            write(&doc);
        }
        Ok(None) => assert!(bytes.starts_with(b"PK"), "a model's name and no package"),
        Err(words) => check_refusal(&words),
    }
}

/// What opened is written as a BPMN file that opens, or is refused in words: a drawing of a file without one element has nothing to write. The settings of other programs and the technical
/// details in it have no part in that, and the file without them is one of the same drawing.
fn write(doc: &Document) {
    let written = shown_again(doc);
    let mut plain = doc.clone();
    if doc.diacraft_child_as_given(SETTINGS).is_some() && plain.set_diacraft_child_as_given(SETTINGS, None) {
        assert!(shown_again(&plain) == written, "a setting or a detail is read as a part of the drawing");
    }
}

/// What the BPMN file of `doc` shows when it is opened. `None` when there is none, which is said in words.
fn shown_again(doc: &Document) -> Option<Vec<Shown>> {
    file_of(doc).map(|bytes| shown(&again(&bytes))).map_err(|words| check_refusal(&words)).ok()
}

/// The drawing of `bytes`, a file that DiaCraft wrote.
fn again(bytes: &[u8]) -> Document {
    const NAME: &str = "again.bpmn";
    assert!(file_limit(NAME, b"").is_some_and(|most| bytes.len() as u64 <= most), "{} bytes are written", bytes.len());
    match bpmnfile::read_unattended(bytes, NAME) {
        Ok(Some((doc, _))) => doc,
        Ok(None) => panic!("what is written is no model"),
        Err(words) => panic!("what is written does not open: {words}\n{}", String::from_utf8_lossy(bytes)),
    }
}

/// What each page of `doc` shows: its shapes with their texts, those in a group too, and what is glued to what.
fn shown(doc: &Document) -> Vec<Shown> {
    let pages = doc.pages.iter().map(|page| Shown {
        shapes: page.shapes.walk().map(|(shape, _)| (shape.id, shape.text.clone())).collect(),
        glue: page.connects.iter().map(|glue| (glue.from_sheet, glue.to_sheet)).collect(),
    });
    pages.collect()
}

fn check_refusal(words: &str) {
    assert!(!words.is_empty() && words.chars().count() <= 500, "{words}");
}
