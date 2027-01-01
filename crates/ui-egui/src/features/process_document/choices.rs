//! What the Process Document card holds of the choices but the pages, and how `process.document` and `process.document_set` are told of them.

use diacraft_engine::process_doc::{Kinds, Order, Paper};
use serde_json::{Map, Value};

/// The orders by the word the commands take.
const ORDERS: [(&str, Order); 3] = [("flow", Order::Flow), ("name", Order::Name), ("drawing", Order::Drawing)];

/// The papers by the word the commands take.
const PAPERS: [(&str, Paper); 2] = [("a4", Paper::A4), ("letter", Paper::Letter)];

/// The choices as the card shows them, and the defaults they are held against.
pub(super) struct Choices {
    pub(super) title: String,
    pub(super) subtitle: String,
    pub(super) kinds: Kinds,
    pub(super) order: Order,
    pub(super) landscape: bool,
    pub(super) notes: bool,
    pub(super) black_and_white: bool,
    pub(super) unused_resources: bool,
    pub(super) contents: bool,
    pub(super) shape_data: bool,
    pub(super) paper: Paper,
    /// What `process.document_options` answers as `defaults`.
    defaults: Map<String, Value>,
}

impl Choices {
    /// The choices that `answer`, what `process.document_options` said, holds for a call without any.
    pub(super) fn read(answer: &Value) -> Choices {
        let options = &answer["options"];
        let text = |key: &str| options[key].as_str().unwrap_or_default().to_owned();
        let flag = |key: &str, unsaid: bool| options[key].as_bool().unwrap_or(unsaid);
        let told = |kind: &str| options["kinds"].as_array().is_none_or(|kinds| kinds.iter().any(|k| k == kind));
        Choices {
            title: text("title"),
            subtitle: text("subtitle"),
            kinds: Kinds { activities: told("activities"), gateways: told("gateways"), events: told("events"), data: told("data") },
            order: word_of(&options["order"], &ORDERS).unwrap_or_default(),
            landscape: flag("landscape", true),
            notes: flag("annotations", true),
            black_and_white: flag("black_and_white", false),
            unused_resources: flag("unused_resources", true),
            contents: flag("contents", true),
            shape_data: flag("shape_data", true),
            paper: word_of(&options["paper"], &PAPERS).unwrap_or(Paper::A4),
            defaults: answer["defaults"].as_object().cloned().unwrap_or_default(),
        }
    }

    /// Gives the report the name the window gives the drawing, `Drawing1`, where the engine knows none and took the first page's: the title of a drawing that has
    /// neither a file nor a title of its own. A title the drawing keeps stays.
    pub(super) fn name_an_unnamed_drawing(&mut self, name: &str) {
        if self.default_of("title") == self.title.as_str() {
            name.clone_into(&mut self.title);
        }
        self.defaults.insert("title".to_owned(), Value::from(name));
    }

    /// The word the commands take for the order chosen.
    pub(super) fn order_word(&self) -> &'static str {
        ORDERS.iter().find(|(_, order)| *order == self.order).map_or("flow", |(word, _)| *word)
    }

    /// The word the commands take for the paper chosen.
    pub(super) fn paper_word(&self) -> &'static str {
        PAPERS.iter().find(|(_, paper)| *paper == self.paper).map_or("a4", |(word, _)| *word)
    }

    /// Every choice as `process.document` takes it, with the pages `pages`. A title left blank is the default's: the report is made in a copy of the drawing, which has no name.
    pub(super) fn report(&self, pages: &[u32]) -> Map<String, Value> {
        let mut params = self.named(pages);
        if self.title.trim().is_empty() {
            params.insert("title".to_owned(), self.default_of("title"));
        }
        params
    }

    /// Every choice as `process.document_set` takes it: one that equals its default is `null`, so that it goes on following the drawing.
    pub(super) fn kept(&self, pages: &[u32]) -> Map<String, Value> {
        let mut params = self.named(pages);
        for (key, value) in &mut params {
            if *value == self.default_of(key) || (key == "title" && self.title.trim().is_empty()) || (key == "pages" && self.pages_are_default(pages))
            {
                *value = Value::Null;
            }
        }
        params
    }

    fn default_of(&self, key: &str) -> Value {
        self.defaults.get(key).cloned().unwrap_or(Value::Null)
    }

    /// Whether `pages` are those a call without a choice takes.
    fn pages_are_default(&self, pages: &[u32]) -> bool {
        let mut chosen = pages.to_vec();
        chosen.sort_unstable();
        let mut default: Vec<u32> =
            self.defaults.get("pages").and_then(Value::as_array).map(|ids| ids.iter().filter_map(page_id).collect()).unwrap_or_default();
        default.sort_unstable();
        chosen == default
    }

    fn named(&self, pages: &[u32]) -> Map<String, Value> {
        let kinds =
            [("activities", self.kinds.activities), ("gateways", self.kinds.gateways), ("events", self.kinds.events), ("data", self.kinds.data)];
        let told: Vec<Value> = kinds.into_iter().filter(|(_, told)| *told).map(|(kind, _)| Value::from(kind)).collect();
        let flags = [
            ("landscape", self.landscape),
            ("annotations", self.notes),
            ("black_and_white", self.black_and_white),
            ("unused_resources", self.unused_resources),
            ("contents", self.contents),
            ("shape_data", self.shape_data),
        ];
        let mut params: Map<String, Value> = flags.into_iter().map(|(key, on)| (key.to_owned(), Value::from(on))).collect();
        params.insert("title".to_owned(), Value::from(self.title.trim()));
        params.insert("subtitle".to_owned(), Value::from(self.subtitle.as_str()));
        params.insert("pages".to_owned(), Value::from(pages));
        params.insert("kinds".to_owned(), Value::Array(told));
        params.insert("order".to_owned(), Value::from(self.order_word()));
        params.insert("paper".to_owned(), Value::from(self.paper_word()));
        params
    }
}

/// The page id that `value` is.
pub(super) fn page_id(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|id| u32::try_from(id).ok())
}

/// The item of `items` whose word `value` is.
fn word_of<T: Copy>(value: &Value, items: &[(&str, T)]) -> Option<T> {
    let word = value.as_str()?;
    items.iter().find(|(name, _)| *name == word).map(|(_, item)| *item)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/process_document/choices/tests.rs"]
mod tests;
