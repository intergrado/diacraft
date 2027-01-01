//! What the things of a recipe say: names, notes, categories, rows of Shape Data and ids, some of which no file may hold.

use std::sync::Arc;

use diacraft_bpmn::write::model::{Common, Key, Row, Text};

use super::Recipe;

const WORDS: [&str; 13] =
    ["", "", "Pay", "a<b>&\"'\n\t]]>z", "\u{1}", " ", "e\u{301}\u{202E}", "\u{FFFE}x\u{0}", "=x", "BpmnTaskType", "T1", "1.50", "\u{1F468}\u{200D}"];
/// Ids that are alike, that are no XML names, and that the writer would make itself.
const IDS: [&str; 10] = ["T1", "T1", "T1_di", "9 x", "a:b", "", "definitions", "event_1_2", "activity_1_3_io", "process_2"];
const SPACES: [&str; 5] = ["urn:a", "urn:a\nb", "", "http://www.omg.org/spec/BPMN/20100524/MODEL", "http://www.w3.org/2000/xmlns/"];

impl Recipe<'_> {
    pub(super) fn word(&mut self) -> Option<Text> {
        self.bytes.one_of(&WORDS).map(Text::from)
    }

    pub(super) fn id(&mut self) -> Option<Text> {
        self.bytes.one_of(&IDS).map(Text::from)
    }

    /// A namespace that the drawing keeps, or none.
    pub(super) fn namespace(&mut self) -> Option<Option<Text>> {
        let space = self.bytes.one_of(&SPACES)?;
        Some(self.bytes.flag()?.then(|| Text::from(space)))
    }

    /// What the element of `key` says.
    pub(super) fn common(&mut self, key: Key) -> Option<Common> {
        let (name, says) = (self.word()?, self.bytes.byte()?);
        let mut common = Common { name, ..plain(key) };
        if says & 1 != 0 {
            common.documentation = self.word()?;
        }
        for _ in 0..(says >> 1) % 3 {
            common.categories.push(self.word()?);
        }
        for _ in 0..(says >> 3) % 3 {
            common.rows.push(self.row()?);
        }
        Some(common)
    }

    pub(super) fn row(&mut self) -> Option<Row> {
        let (says, name, value) = (self.bytes.byte()?, self.word()?, self.word()?);
        let said = |bit: u8| says & bit != 0;
        Some(Row {
            name,
            label: said(1).then(|| Text::clone(&value)),
            kind: said(2).then(|| Text::from("number")),
            unit: said(4).then(|| Text::clone(&value)),
            is_hidden: said(8).then_some(said(16)),
            asks: said(32).then_some(said(16)),
            value: said(64).then_some(value),
            ..Row::default()
        })
    }
}

/// The element of `key`, which says nothing.
pub(in super::super) fn plain(key: Key) -> Common {
    Common { key, name: Text::default(), documentation: Text::default(), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}
