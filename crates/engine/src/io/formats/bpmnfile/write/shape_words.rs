//! What a shape of the drawing says in its text and in its Shape Data rows, as the elements of a file ask it.

use std::collections::HashSet;

use diacraft_bpmn::MAX_TEXT_CHARS;
use diacraft_bpmn::write::model::Text;
use diacraft_doc::{ShapeRef, ShapeType, SheetRef, TextPart};

use crate::draw::shapedata::truth;
use crate::draw::subprocess::activity::text_of;
use crate::draw::{Reader, name_in_summary, shown_parts_with};
use crate::solutions::process::words::Word;
use crate::stencil::store::taken_names::kind_of;

/// How many levels of groups are looked down for the member that shows the text.
const MAX_LEVELS: usize = 8;

/// The most members of one group looked at, from its last, for one that is drawn.
const MAX_MEMBERS: usize = 5_000;

/// The words of one shape.
pub(super) struct ShapeWords<'r, 'd> {
    reader: &'r Reader<'d>,
    at: &'r ShapeRef,
    sheet: SheetRef,
}

impl<'r, 'd> ShapeWords<'r, 'd> {
    pub(super) fn new(reader: &'r Reader<'d>, at: &'r ShapeRef) -> ShapeWords<'r, 'd> {
        ShapeWords { reader, at, sheet: SheetRef::Shape(at.clone()) }
    }

    pub(super) fn sheet(&self) -> &SheetRef {
        &self.sheet
    }

    /// The text the shape shows, its fields worked out, with its line ends as line feeds and no blank at either end. A figure made of members shows its text in the last one, where typing on
    /// it puts it. The row `BpmnName` is never taken for it: a person who empties a label gets an empty label.
    pub(super) fn name(&self) -> String {
        let mut at = self.at.clone();
        for _ in 0..MAX_LEVELS {
            let shown = self.text_at(&at);
            if !shown.is_empty() {
                return shown;
            }
            let Some(shape) = self.reader.resolver().shape(&at) else { break };
            let mut members = shape.children.iter().enumerate().rev().take(MAX_MEMBERS);
            let last = members.find(|(_, member)| !member.del && member.kind != ShapeType::Guide);
            let Some(last) = last.and_then(|(place, _)| u32::try_from(place).ok()) else { break };
            at = at.child(last);
        }
        String::new()
    }

    /// What names the shape in the summary: its text on one line, else the name of its master, else its own name.
    pub(super) fn case(&self) -> String {
        let name = self.name();
        if !name.is_empty() {
            return name.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        let resolver = self.reader.resolver();
        let master = resolver.shape(self.at).and_then(|shape| shape.master).and_then(|id| resolver.master(id));
        let named = master.and_then(|master| kind_of(master));
        named.map_or_else(|| name_in_summary(self.reader, self.at), str::to_owned)
    }

    /// What the Shape Data row `row` says, as it is. Empty for a row the shape lacks.
    pub(super) fn text(&self, row: &str) -> String {
        text_of(self.reader, &self.sheet, row).unwrap_or_default()
    }

    /// The same with no blank at either end.
    pub(super) fn row(&self, row: &str) -> String {
        self.text(row).trim().to_owned()
    }

    /// The categories that the shape is in, each once: what stands between the semicolons of its row. `on_cut` is called for each that is too long.
    pub(super) fn categories(&self, mut on_cut: impl FnMut()) -> Vec<Text> {
        let said = self.text("BpmnCategories");
        let mut met = HashSet::new();
        let each = said.split(';').map(str::trim).filter(|category| !category.is_empty() && met.insert(*category));
        each.map(|category| cut(category, &mut on_cut)).collect()
    }

    /// The item that the list row `row` says: its first for a row that is not there, is empty or holds a word that is no item.
    pub(super) fn item<W: Word>(&self, row: &str) -> W {
        W::read(&self.row(row)).unwrap_or(W::FIRST)
    }

    /// Whether the yes-or-no row `row` says yes.
    pub(super) fn is_true(&self, row: &str) -> bool {
        truth(&self.row(row)).unwrap_or(false)
    }

    fn text_at(&self, at: &ShapeRef) -> String {
        let parts = shown_parts_with(self.reader.worked(), at);
        let texts = parts.iter().filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.as_ref()),
            TextPart::Fld { text, .. } => Some(text.as_ref()),
            _ => None,
        });
        let text: String = texts.collect();
        text.replace("\r\n", "\n").replace(['\r', '\u{b}', '\u{2028}', '\u{2029}'], "\n").trim().to_owned()
    }
}

/// `text` as the file holds it: its first [`MAX_TEXT_CHARS`] characters, and `on_cut` is called when it has more.
pub(super) fn cut(text: &str, on_cut: impl FnOnce()) -> Text {
    match text.char_indices().nth(MAX_TEXT_CHARS) {
        Some((end, _)) => {
            on_cut();
            Text::from(text.get(..end).unwrap_or_default())
        }
        None => Text::from(text),
    }
}
