//! The patterns that the lists of fill patterns, line patterns and line ends offer after their own entries: those of the open stencils, DiaCraft's own and files, and those of the
//! drawing. A pattern stands once: one of the drawing that is a copy of a built-in one is left out while that one is offered, and so are hidden patterns and those with nothing in them.

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{Value, json};

use super::PatternUse;
use crate::app::DiacraftApp;
use crate::stencils::{Kind, MasterInfo, master_of};

/// The id of the drawing's own masters among the stencils.
pub(crate) const DRAWING: &str = "document";

/// A pattern that a list offers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PatternOffer {
    pub master: MasterInfo,
    /// The name that shapes know it by (its `NameU`), which `shape.formatting` gives.
    pub used_as: String,
    /// The built-in master it is a copy of, for a pattern of the drawing.
    built_in: Option<String>,
    /// What tells one state of the pattern from another: its `UniqueID`, for a pattern of the drawing.
    pub version: String,
}

/// The drawing's own patterns as last read.
#[derive(Default)]
pub(crate) struct OwnPatterns {
    /// The generation and the revision they were read of; `None` before the first reading.
    read_of: Option<(u64, u64)>,
    list: Arc<Vec<PatternOffer>>,
}

impl PatternOffer {
    fn of(master: MasterInfo) -> PatternOffer {
        PatternOffer { used_as: master.name.clone(), built_in: None, version: String::new(), master }
    }

    /// A row of `pattern.list` for the drawing; `None` for a pattern with nothing in it.
    fn read(row: &Value) -> Option<PatternOffer> {
        if row.get("empty").and_then(Value::as_bool) != Some(false) {
            return None;
        }
        let text = |key: &str| row.get(key).and_then(Value::as_str).map(str::to_owned);
        let master = master_of(row, Some(DRAWING), None)?;
        let used_as = text("name_u").unwrap_or_else(|| master.name.clone());
        Some(PatternOffer { master, used_as, built_in: text("built_in"), version: text("unique_id").unwrap_or_default() })
    }

    /// The parameters of `format.shape` that put the pattern on the selection as `key`.
    pub(crate) fn params(&self, key: &str) -> Value {
        let mut params = json!({ key: self.master.id });
        if let (Some(stencil), Some(map)) = (&self.master.stencil, params.as_object_mut()) {
            map.insert("pattern_stencil".to_owned(), json!(stencil));
        }
        params
    }

    /// The last part of the name of its element: the master's id, after the stencil's for one that is not built in.
    pub(crate) fn element(&self) -> String {
        match &self.master.stencil {
            Some(stencil) => format!("{stencil}.{}", self.master.id),
            None => self.master.id.clone(),
        }
    }

    /// Whether the shapes that name the pattern `name` have this one.
    pub(crate) fn is_worn(&self, name: Option<&str>) -> bool {
        name.is_some_and(|name| name == self.used_as)
    }
}

impl DiacraftApp {
    /// The patterns of `kind` that a list offers, in the order of the Shapes window's stencils and then of the drawing's masters.
    pub(crate) fn pattern_offers(&mut self, kind: PatternUse) -> Vec<PatternOffer> {
        let list = self.stencil_list();
        let mut seen = HashSet::new();
        let of_stencils = list
            .iter()
            .filter(|s| s.kind == Kind::Normal && s.id != DRAWING)
            .flat_map(|s| s.masters.iter().chain(s.patterns.iter()))
            .filter(|m| m.pattern == Some(kind) && seen.insert(m.key()))
            .cloned()
            .map(PatternOffer::of);
        let mut offers: Vec<PatternOffer> = of_stencils.collect();
        let own = self.own_patterns();
        let listed = |offer: &PatternOffer| offer.built_in.as_ref().is_some_and(|id| seen.contains(id));
        offers.extend(own.iter().filter(|offer| offer.master.pattern == Some(kind) && !listed(offer)).cloned());
        offers
    }

    /// The drawing's own patterns, read once for each revision. In the window of a master there are none: the drawing's masters are not in its document.
    fn own_patterns(&mut self) -> Arc<Vec<PatternOffer>> {
        if self.session.master_windows().any(|window| window.in_front) {
            return Arc::default();
        }
        let key = (self.ui.generation, self.session.revision());
        let held = &self.ui.stencils.own_patterns;
        if held.read_of == Some(key) {
            return Arc::clone(&held.list);
        }
        let answer = self.session.execute("pattern.list", &json!({})).ok();
        let rows = answer.as_ref().and_then(|answer| answer.get("patterns")).and_then(Value::as_array);
        let list = Arc::new(rows.map(|rows| rows.iter().filter_map(PatternOffer::read).collect::<Vec<_>>()).unwrap_or_default());
        self.ui.stencils.own_patterns = OwnPatterns { read_of: Some(key), list: Arc::clone(&list) };
        list
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/pattern_use/offers/tests.rs"]
mod tests;
