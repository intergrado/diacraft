//! The styles of one family that a part holds: the index of them by their attributes, the look for one in it, and a copy of one with tab stops of its own.

use std::collections::HashMap;

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{Fam, StyleDef};
use crate::write::paragraphs::tab_stops::{self, Stop};
use crate::write::splice::attrs::OPACITY;

/// The canonical key of each style of one family to its place among the part's definitions. Nothing walks it: a style edited where it stands is a miss
/// when the index is asked (`Editor::existing_style`), since a walk of every key for each edit in place would be quadratic in the edits.
pub(crate) type StyleKeys = HashMap<String, usize>;

impl Editor<'_, '_> {
    /// The name of a style the part holds with exactly the attributes `key` says, counted as named once more.
    pub(super) fn existing_style(&mut self, family: Fam, key: &str) -> Result<Option<String>, WriteError> {
        let prop = if family == Fam::Text { 2 } else { 1 };
        if !self.texts.index.contains_key(&family) {
            let defs: Vec<(usize, StyleDef)> =
                self.book.as_ref().map(|b| b.defs.iter().cloned().enumerate().filter(|(_, d)| d.family == family).collect()).unwrap_or_default();
            let mut index: HashMap<String, usize> = HashMap::new();
            index.try_reserve(defs.len()).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: defs.len() as u64 })?;
            for (i, def) in &defs {
                self.work.order_steps = self.work.order_steps.saturating_add(1);
                // A style this save edited where it stands no longer says what the file's bytes say of it.
                if self.texts.edited.contains(i) {
                    continue;
                }
                if let Some(k) = self.style_key(def, prop)? {
                    index.entry(k).or_insert(*i);
                }
            }
            self.texts.index.insert(family, index);
        }
        // A style edited where it stands **after** the index was made is a miss as it is when the index is made later (above): what the index says of it is what the file
        // said, and the style says something else now. Looked at here, one look for a key, and not the index walked at each edit.
        let Some(i) = self.texts.index.get(&family).and_then(|m| m.get(key)).copied().filter(|i| !self.texts.edited.contains(i)) else {
            return Ok(None);
        };
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a retext without the styles of the part"))?;
        let name = book.defs.get(i).map(|d| d.name.clone());
        book.add_reference(i);
        Ok(name)
    }

    /// The canonical attributes of a style of the part that holds exactly one properties element of kind `prop` (1 paragraph, 2 text), written empty, and
    /// names no parent and no other attribute but its name and family: the style a row's attributes can stand for. `None` for any other.
    pub(super) fn style_key(&mut self, def: &StyleDef, prop: usize) -> Result<Option<String>, WriteError> {
        let Some(props) = def.props.get(prop).copied().flatten() else { return Ok(None) };
        if !props.empty || def.props.iter().enumerate().any(|(k, p)| k != prop && p.is_some()) {
            return Ok(None);
        }
        let bytes = self.bytes;
        let blank = |from: usize, to: usize| bytes.get(from..to).is_some_and(diacraft_container::xml_scan::is_blank);
        if !blank(def.open.1, props.open.0) || !blank(props.end, def.close_start) {
            return Ok(None);
        }
        let mut spans: Vec<AttrSpan> = Vec::new();
        self.work.charge_attribute_bytes(def.open.1.saturating_sub(def.open.0))?;
        tag_attributes(bytes, def.open.0, def.open.1, &mut spans).ok_or(WriteError::Mismatch("a style tag the writer cannot read"))?;
        for a in &spans {
            let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1).unwrap_or_default()).unwrap_or_default();
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let Some((prefix, local)) = name.split_once(':') else { return Ok(None) };
            let ns = self.scopes.ns_of_prefix(def.scope, prefix, self.work);
            if !(ns == Ns::Style && matches!(local, "name" | "family")) {
                return Ok(None);
            }
        }
        spans.clear();
        self.work.charge_attribute_bytes(props.open.1.saturating_sub(props.open.0))?;
        tag_attributes(bytes, props.open.0, props.open.1, &mut spans).ok_or(WriteError::Mismatch("a style tag the writer cannot read"))?;
        let mut parts: Vec<String> = Vec::new();
        for a in &spans {
            let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1).unwrap_or_default()).unwrap_or_default();
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let Some((prefix, local)) = name.split_once(':') else { return Ok(None) };
            let (ns, apart) = self.scopes.ns_of_prefix_exact(props.scope, prefix, self.work);
            // Another program's `opacity` is not LibreOffice's, which a row's is: the style stands for no row.
            if ns == Ns::Other && local == OPACITY && !apart {
                return Ok(None);
            }
            let value = crate::package::unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default());
            parts.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: parts.len() as u64 })?;
            parts.push(format!("{ns:?}:{local}={value}"));
        }
        parts.sort_unstable();
        Ok(Some(parts.join(";")))
    }

    /// The copy `copy` of the paragraph style `def` (`None`: the style as it is) with `stops` for its tab stops; `None` when that changes nothing.
    pub(super) fn restopped(&mut self, def: &StyleDef, copy: Option<String>, stops: &[Stop]) -> Result<Option<String>, WriteError> {
        const NOT_TEXT: WriteError = WriteError::Mismatch("a style that is not text");
        let source = self.bytes.get(def.lead..def.end).ok_or(WriteError::Mismatch("a style that is not in the part"))?;
        let source = std::str::from_utf8(source).map_err(|_| NOT_TEXT)?;
        let text = copy.as_deref().unwrap_or(source);
        let pfx = Pfx::of(&mut self.scopes, def.scope, self.work);
        // The properties element by the name the style opens it with, else by the writer's own.
        let written = def.props.get(1).copied().flatten().and_then(|props| self.bytes.get(props.open.0 + 1..props.open.1));
        let written = written.and_then(|tag| std::str::from_utf8(tag).ok()?.split(|c: char| c.is_whitespace() || matches!(c, '/' | '>')).next());
        let name = written.map_or_else(|| format!("{}:paragraph-properties", pfx.style), str::to_owned);
        self.work.charge_copy(text.len(), self.limits)?;
        let made = tab_stops::placed(text, &name, &tab_stops::element(stops, &pfx.style, self.unit)).ok_or(NOT_TEXT)?;
        Ok((made != source).then_some(made))
    }
}
