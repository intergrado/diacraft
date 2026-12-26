//! The settings of other programs in a BPMN file there and back: opened, taken through every format that a drawing is saved
//! in, changed by commands, and saved as BPMN. Two settings are the same when they say the same. A drawing's data is read here by the tests' own reader (`kept`).

pub(super) mod composed;
mod files;
pub(super) mod hostile;
mod kept;
mod limits;
mod vectors;
mod walk;

use diacraft_container::xml::{El, parse};
use diacraft_doc::RawNode;
use diacraft_engine::Session;
use diacraft_sheetxml::passthrough::raw_element;
use serde_json::{Value as Json, json};

use crate::io::formats::bpmnfile::settings::{ROW, data};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The file. Its root gives the prefix `dc` to another namespace than a writer of BPMN does.
const SCOPES: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:t="http://example.com/pay" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:a="urn:example:one" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" targetNamespace="http://example.com/pay"><process id="P">
  <task id="T" dc:creator="Ann" a:mode="x">
    <extensionElements>
      <a:one ref="t:T"/>
      <a:two xmlns:a="urn:example:two"/>
      <kind xmlns="urn:example:three" xsi:type="a:Kind"/>
      <plain xmlns=""/>
      <a:typed xsi:type="tExpression"/>
    </extensionElements>
  </task>
</process></definitions>"#;

/// The setting, and its file.
const TEXTS: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay"><process id="P">
  <task id="T"><extensionElements><!--first--><acme:t a="1&#10;2&#9;3">x&#13;y]]&gt;<?go now?><!--c--><![CDATA[<b>]]> </acme:t></extensionElements></task>
</process></definitions>"#;

/// The drawing of the BPMN file `file`.
pub(super) fn drawing_of(file: &str) -> Session {
    let dir = Dir::new();
    opened(&dir.write("m.bpmn", file.as_bytes()))
}

/// The BPMN file of the drawing of `s`, and what the export says of it. The drawing is not bound to that file.
pub(super) fn exported(s: &mut Session) -> (String, Json) {
    let dir = Dir::new();
    let answer = run(s, "file.export", json!({"path": dir.path("out.bpmn")}));
    (String::from_utf8(dir.read("out.bpmn")).unwrap(), answer)
}

/// The classes of the summary of an export that are about settings, each with its count.
pub(super) fn settings_classes(answer: &Json) -> Vec<(String, u64)> {
    let notes = answer["written"]["notes"].as_array().unwrap().iter();
    let ours = notes
        .filter_map(|note| Some((note["class"].as_str().unwrap().strip_prefix("bpmn_write_settings_")?.to_owned(), note["count"].as_u64().unwrap())));
    ours.collect()
}

/// The BPMN file of the drawing of `s`, whose summary says of the settings that some were written and nothing else.
#[track_caller]
fn whole(s: &mut Session) -> String {
    let (file, answer) = exported(s);
    let classes = settings_classes(&answer);
    assert!(matches!(classes.as_slice(), [(class, _)] if class == "written"), "{classes:?}");
    file
}

/// Makes the entries `entries` what the drawing of `s` holds, in the place of those it has. The rows stay.
pub(super) fn hold(s: &mut Session, entries: &str) {
    let data = raw_element(&parse(data(entries).as_bytes()).unwrap());
    let Some(RawNode::Element(held)) = data.children.into_iter().next() else { panic!("no element") };
    s.edit("test: entries", |doc| {
        assert!(doc.set_diacraft_child_as_given(ROW, Some(held.children)));
        Ok(())
    })
    .unwrap();
}

/// `el` and everything in it, each before what it holds.
pub(super) fn everything(el: &El) -> Vec<&El> {
    let (mut found, mut left) = (Vec::new(), vec![el]);
    while let Some(el) = left.pop() {
        found.push(el);
        let held: Vec<&El> = el.elements().collect();
        left.extend(held.into_iter().rev());
    }
    found
}
