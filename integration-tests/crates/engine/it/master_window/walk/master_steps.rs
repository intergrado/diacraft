//! The steps of a walk on the masters themselves: make one, rename it, change its properties and delete it, and calls that are refused.

use diacraft_engine::test_support::side_document;
use serde_json::{Value, json};

use super::reads::{has_instance, is_group_master, master_ids, master_name};
use super::{Walk, path_text, place, with_key};

impl Walk {
    pub(super) fn new_master(&mut self) {
        let stencil = if self.below(4) == 0 {
            let list = self.editable_stencils();
            self.pick(list.len()).and_then(|i| list.get(i).cloned())
        } else {
            None
        };
        let unique = format!("Made{}_{}", self.seed % 100_000, self.step);
        let taken = if self.below(10) == 0 {
            self.drawing().masters.iter().find_map(|m| m.name.as_deref().or(m.name_u.as_deref()).map(str::to_owned))
        } else {
            None
        };
        let mut params = json!({
            "name": taken.unwrap_or(unique),
            "prompt": format!("Prompt {}", self.step),
            "keywords": format!("key {}", self.step % 7),
            "icon_size": self.below(5),
            "align_name": self.below(4),
            "match_by_name": self.coin(),
        });
        if let Some(id) = stencil {
            params = with_key(params, "stencil", json!(id));
        }
        self.command(None, "master.new", params);
    }

    /// A master of one or two shapes of a page, in the drawing or in a stencil open for editing.
    pub(super) fn master_from_shapes(&mut self) {
        let target = self.drawing_target();
        let pages = self.page_shapes();
        let Some((page, ids)) = self.pick(pages.len()).and_then(|i| pages.get(i).cloned()) else {
            self.command(target, "master.from_shapes", json!({"page": self.first_page(), "shapes": []}));
            return;
        };
        let Some((first, first_id)) = self.pick(ids.len()).and_then(|i| ids.get(i).map(|id| (i, *id))) else {
            return;
        };
        let mut chosen = vec![first_id];
        if ids.len() >= 2 && self.coin() {
            chosen.extend(self.pick(ids.len() - 1).and_then(|offset| ids.get((first + 1 + offset) % ids.len()).copied()));
        }
        let stencil = if self.below(3) == 0 {
            let list = self.editable_stencils();
            self.pick(list.len()).and_then(|i| list.get(i).cloned())
        } else {
            None
        };
        let name = format!("From{}_{}", self.seed % 100_000, self.step);
        let mut params = json!({"page": page, "shapes": chosen, "name": name, "take": self.below(4) == 0});
        if let Some(id) = stencil {
            params = with_key(params, "stencil", json!(id));
        }
        self.command(target, "master.from_shapes", params);
    }

    /// A rename, now and then to a name that another master of the drawing holds.
    pub(super) fn rename_master(&mut self) {
        let Some((stencil, master)) = self.master_target() else {
            return;
        };
        let taken = if self.below(5) == 0 { self.drawing().masters.iter().find_map(|m| m.name.clone()) } else { None };
        let name = taken.map_or_else(|| format!("Name{}_{}", self.seed % 100_000, self.step), |name| name.to_uppercase());
        self.change_master("master.rename", stencil, master, json!({"master": master, "name": name}));
    }

    pub(super) fn master_properties(&mut self) {
        let Some((stencil, master)) = self.master_target() else {
            return;
        };
        let params = json!({
            "master": master,
            "prompt": format!("Tip {}_{}", self.seed % 1000, self.step),
            "keywords": format!("key{} words{}", self.step % 5, self.seed % 7),
            "align_name": self.below(4),
        });
        self.change_master("master.properties", stencil, master, params);
    }

    pub(super) fn master_icon_size(&mut self) {
        if let Some((stencil, master)) = self.master_target() {
            let params = json!({"master": master, "icon_size": self.below(5)});
            self.change_master("master.properties", stencil, master, params);
        }
    }

    pub(super) fn master_match_by_name(&mut self) {
        if let Some((stencil, master)) = self.master_target() {
            let params = json!({"master": master, "match_by_name": self.coin()});
            self.change_master("master.properties", stencil, master, params);
        }
    }

    /// A delete of a master, a used or an unused one; three masters stay. One that is open in a window is refused.
    pub(super) fn delete_master(&mut self) {
        let doc = self.drawing();
        let live = master_ids(&doc);
        if live.len() <= 3 {
            self.command(None, "master.delete", json!({"masters": [missing_master_id(&live)]}));
            return;
        }
        let one_group = live.iter().filter(|id| is_group_master(&doc, **id)).count() == 1;
        let pool: Vec<u32> = live.iter().copied().filter(|id| !(one_group && is_group_master(&doc, *id))).collect();
        let want_used = self.coin();
        let wanted: Vec<u32> = pool.iter().copied().filter(|id| has_instance(&doc, *id) == want_used).collect();
        let choices = if wanted.is_empty() { pool } else { wanted };
        let Some(chosen) = self.pick(choices.len()).and_then(|i| choices.get(i).copied()) else {
            return;
        };
        self.change_master("master.delete", None, chosen, json!({"masters": [chosen]}));
    }

    /// Calls that the program has to refuse.
    pub(super) fn refusal(&mut self) {
        match self.below(6) {
            0 => {
                let live = master_ids(&self.drawing());
                self.command(None, "master.delete", json!({"masters": [missing_master_id(&live)]}));
            }
            1 => {
                self.command(None, "master.edit", json!({"master": "NoSuchMaster"}));
            }
            2 => {
                self.command(None, "master.close", json!({"document": "drawing", "update": true}));
            }
            3 => {
                let id = self.drawing().masters.iter().next().map(|m| m.id).unwrap_or(0);
                self.command(None, "master.rename", json!({"master": id, "name": ""}));
            }
            4 => {
                let stencils = self.editable_stencils();
                let stencil = stencils.first().cloned().unwrap_or_else(|| "no-such-stencil".to_owned());
                self.command(None, "stencil.save_as", json!({"stencil": stencil, "path": path_text(&place("bad.odg"))}));
            }
            _ => {
                let target = self.drawing_target();
                self.command(target, "master.from_shapes", json!({"page": 9999, "shapes": [1]}));
            }
        }
    }

    /// Runs a rename, a change of properties or a delete of `master`. A master that is open in a window refuses it.
    fn change_master(&mut self, cmd: &str, stencil: Option<String>, master: u32, params: Value) {
        let owner = stencil.as_ref().map_or_else(|| "drawing".to_owned(), |id| format!("stencil:{id}"));
        let windows = self.windows();
        let open = windows.iter().any(|(window, held_by, held)| *held_by == owner && *held == master && self.window_is_of(window, &owner, master));
        let params = match stencil {
            Some(id) => with_key(params, "stencil", json!(id)),
            None => params,
        };
        let (seed, step) = (self.seed, self.step);
        let answer = self.command(None, cmd, params);
        assert!(!(open && answer.is_some()), "seed {seed} step {step} law 1: {cmd} of master {master}, open in a window, was taken: {answer:?}");
    }

    /// Whether the window `window` was opened on the master that has the number `master` of `owner` now: its page is named for it. One
    /// opened on another master that had the number does not hold this one.
    fn window_is_of(&self, window: &str, owner: &str, master: u32) -> bool {
        let title = side_document(&self.s, owner).and_then(|doc| doc.master(master).map(|held| master_name(held)));
        let page = side_document(&self.s, window).and_then(|doc| doc.pages.get(0).map(|page| page.name.to_string()));
        title == page
    }

    /// A master of the drawing, or of a stencil open for editing.
    fn master_target(&mut self) -> Option<(Option<String>, u32)> {
        let stencils = self.editable_stencils();
        if !stencils.is_empty()
            && self.below(3) == 0
            && let Some(id) = self.pick(stencils.len()).and_then(|i| stencils.get(i).cloned())
        {
            let masters = self.stencil_masters(&id);
            if let Some(master) = self.pick(masters.len()).and_then(|i| masters.get(i).copied()) {
                return Some((Some(id), master));
            }
        }
        let ids = master_ids(&self.drawing());
        let index = self.pick(ids.len())?;
        ids.get(index).map(|id| (None, *id))
    }
}

fn missing_master_id(live: &[u32]) -> u32 {
    (0_u32..=10_000).find(|id| !live.contains(id)).unwrap_or(u32::MAX)
}
