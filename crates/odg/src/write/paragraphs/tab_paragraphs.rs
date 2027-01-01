//! What the paragraphs of one text say of their tabs, and the values made of it with what their rows say besides.

use std::collections::HashMap;
use std::sync::Arc;

use crate::read::values::names::Ns;
use crate::write::paragraphs::runs::{Part, Props};
use crate::write::paragraphs::tab_stops::{DISTANCE, Said, Tabs};
use crate::write::styling::stylemap::{Op, Val};

/// What the paragraphs of one text say of their tabs, **worked out once for each pair of rows** that they use, and each combination with what a row says besides made once: paragraphs on the same
/// rows share one value, however many they are.
pub(crate) struct Paragraphs {
    said: HashMap<Rows, Option<Arc<Said>>>,
    made: HashMap<(String, Rows), Arc<Props>>,
}

/// The rows a paragraph uses, `Paragraph` and `Tabs`, and whether it holds a tab character.
pub(crate) type Rows = (u32, u32, bool);

impl Paragraphs {
    /// What the paragraphs of the rows `rows` say of the tabs of `tabs`.
    pub(crate) fn of(mut tabs: Tabs<'_, '_, '_>, rows: impl Iterator<Item = Rows>, steps: &mut u64) -> Paragraphs {
        let mut said = HashMap::new();
        // (A text that has no stop and no distance is not walked. The walk of the paragraphs is charged by who writes them.)
        for rows @ (pp, tp, has_tab) in rows.into_iter().take(if tabs.can_say() { usize::MAX } else { 0 }) {
            said.entry(rows).or_insert_with(|| {
                let made = tabs.said((pp, tp), has_tab, steps);
                // A step for each stop that each value made of this one holds.
                *steps = steps.saturating_add(made.as_ref().map_or(0, |said| said.stops.len() as u64));
                made.map(Arc::new)
            });
        }
        Paragraphs { said, made: HashMap::new() }
    }

    /// `props` (`None`: a row that writes nothing) with what the paragraph of the rows `rows` says of its tabs beside what it says.
    pub(crate) fn over(&mut self, props: Option<Arc<Props>>, rows: Rows) -> Option<Arc<Props>> {
        let Some(Some(said)) = self.said.get(&rows) else { return props };
        let key = (props.as_ref().map_or_else(String::new, |props| props.key.clone()), rows);
        Some(Arc::clone(self.made.entry(key).or_insert_with(|| with_tabs(props, said))))
    }
}

/// `props` with the tabs `said` beside what it says.
fn with_tabs(props: Option<Arc<Props>>, said: &Said) -> Arc<Props> {
    let mut made = props.unwrap_or_else(|| Arc::new(Props::nothing()));
    let row = Arc::make_mut(&mut made);
    if let Some(distance) = said.distance {
        let op = Op { prop: 1, ns: Ns::Style, local: "tab-stop-distance", val: Val::Length(distance) };
        row.key.push_str(&format!("distance={distance};"));
        row.ops.push(op.clone());
        row.parts.push(Part { id: DISTANCE, sig: distance.to_string(), ops: vec![op], faces: Vec::new() });
    }
    for stop in &said.stops {
        row.key.push_str(&format!("tab={},{};", stop.place, stop.alignment));
    }
    row.stops.clone_from(&said.stops);
    made
}
