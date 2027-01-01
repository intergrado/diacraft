//! Copying masters into a stencil of My Shapes from a master's menu (`master.add_to_my_shapes`): which masters the menu acts on, and what the status bar says.

use diacraft_i18n::{filled, tl, tn};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::stencils::MasterInfo;

/// The masters to copy that stand in one stencil.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    /// The id of the stencil they are copied from.
    pub stencil: String,
    /// Their ids.
    pub masters: Vec<String>,
}

impl DiacraftApp {
    /// The masters the menu of `tile` acts on, by the stencil each is in: the selected ones where `tile` is one of them, else `tile` alone. `shown` is the stencil a
    /// master with no stencil of its own stands in.
    pub(super) fn masters_for_my_shapes(&mut self, tile: &MasterInfo, shown: &str) -> Vec<Source> {
        let acted = if self.ui.stencils.pane.selection.contains(&tile.key()) { self.selected_masters() } else { vec![tile.clone()] };
        let mut sources: Vec<Source> = Vec::new();
        for master in acted {
            let stencil = master.stencil.or(master.member_of).or_else(|| master.home.map(|home| home.id)).unwrap_or_else(|| shown.to_owned());
            match sources.iter_mut().find(|source| source.stencil == stencil) {
                Some(source) => source.masters.push(master.id),
                None => sources.push(Source { stencil, masters: vec![master.id] }),
            }
        }
        sources
    }

    /// Copies the masters of `sources` into `to`, one `master.add_to_my_shapes` for each stencil they stand in, and says what was added. A new name makes the file
    /// with the first of them, and the rest go to it. A later one that is refused leaves what was added before it, and is said.
    pub(super) fn add_to_my_shapes(&mut self, sources: &[Source], to: &Value) -> diacraft_engine::Result<()> {
        let mut to = to.clone();
        let (mut added, mut title) = (Vec::new(), String::new());
        let mut refused = None;
        for source in sources {
            let params = json!({"stencil": source.stencil, "masters": source.masters, "to": to});
            let answer = match self.execute("master.add_to_my_shapes", &params) {
                Ok(answer) => answer,
                Err(e) if added.is_empty() => return Err(e),
                Err(e) => {
                    refused = Some(e);
                    break;
                }
            };
            let names = answer.get("added").and_then(Value::as_array).into_iter().flatten();
            added.extend(names.filter_map(|master| master.get("name").and_then(Value::as_str).map(str::to_owned)));
            title = answer.get("title").and_then(Value::as_str).unwrap_or_default().to_owned();
            to = answer.get("to").cloned().unwrap_or(to);
        }
        match refused {
            Some(e) => self.say_failure(&e),
            None => self.set_notice(&said(&added, &title)),
        }
        Ok(())
    }
}

/// What the status bar says of the masters `added` to the stencil `title`.
fn said(added: &[String], title: &str) -> String {
    match added {
        [name] => filled(tl!("{name} was added to {stencil}."), &[("name", name), ("stencil", title)]),
        _ => {
            let count = u64::try_from(added.len()).unwrap_or(u64::MAX);
            tn!(count, "{n} master was added to {stencil}.", "{n} masters were added to {stencil}.").replace("{stencil}", title)
        }
    }
}
