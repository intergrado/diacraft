//! Ctrl+Enter on the masters selected in the Shapes window: they are inserted at the middle of what is in view.

use diacraft_i18n::nc_;
use serde_json::{Value, json};

use super::{FREE_PLACE_TRIES, TAKEN, report_words};
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::edit::drags::snapping::sent;
use crate::edit::geom::{self, P};
use crate::host::stencil_host::PersonDrop;
use crate::stencils::MasterInfo;

impl DiacraftApp {
    /// Inserts `masters` on the page on view (Ctrl+Enter), in **one undo step**: each at the middle of the part of the page in view, a
    /// step of the grid down and to the right of the one before while that place is taken (where the reference puts them is not known). The new
    /// shapes are selected.
    pub(crate) fn insert_masters(&mut self, masters: &[MasterInfo]) {
        let Some(page) = self.current_page() else { return };
        let Some(cx) = self.cx_of(page) else { return };
        let snap = Some(self.drop_view(&cx));
        let places = self.free_places(page, &cx, masters.len());
        if let ([master], [at]) = (masters, places.as_slice()) {
            self.drop_master(page, master, *at, snap, None, None);
            return;
        }
        let steps: Vec<Value> = masters
            .iter()
            .zip(&places)
            .map(|(master, at)| json!({"command": "shape.drop", "params": Self::drop_params(page, master, *at, snap)}))
            .collect();
        let params = json!({"commands": steps, "label": nc_!("command", "Insert Shapes")});
        let Some(answer) = self.run_drop("command.batch", &params, PersonDrop::Many { page }) else { return };
        self.finish_insert(page, &answer);
    }

    /// What the window does after several masters were inserted at once on `page` (`command.batch` answered `answer`): the new shapes' preview kept and the shapes selected, and
    /// the dialog the drop asks for.
    pub(crate) fn finish_insert(&mut self, page: u32, answer: &Value) {
        let ids: Vec<u32> = answer
            .get("results")
            .and_then(Value::as_array)
            .map(|results| results.iter().filter_map(|one| id_of(one, "id")).collect())
            .unwrap_or_default();
        if let Some(words) = answer.get("results").and_then(Value::as_array).and_then(|results| results.iter().find_map(report_words)) {
            self.set_notice(&words);
        }
        if !ids.is_empty() {
            self.keep_preview(page, &ids);
            self.select(&ids);
            self.after_user_drop(page, &ids, answer);
        }
    }

    /// `count` places on the page: the first free one from the middle of what is in view, stepping a grid pitch down and to the right, then the next
    /// free one after it, and so on. A place is taken by a shape whose middle, or by a place already chosen, lies within [`TAKEN`]. Once the steps
    /// run off the page the rest go to the middle. The walk looks at no more than [`FREE_PLACE_TRIES`] places more than it needs.
    fn free_places(&mut self, page: u32, cx: &crate::edit::Cx, count: usize) -> Vec<P> {
        self.ensure_scene(page);
        let (w, h) = cx.settings.size;
        let middle = cx.page_at(cx.area.center());
        let base = (sent(middle.0.clamp(0.0, w)), sent(middle.1.clamp(0.0, h)));
        let (gx, gy) = self.grid_pitch(cx);
        let taken = |p: P| self.ui.edit.scene.as_ref().is_some_and(|s| s.items_near(p, TAKEN).any(|i| geom::distance(i.centre(), p) < TAKEN));
        let last = FREE_PLACE_TRIES.saturating_add(u32::try_from(count).unwrap_or(u32::MAX));
        let mut places: Vec<P> = Vec::with_capacity(count);
        let mut step = 0;
        for _ in 0..count {
            let mut chosen = base;
            while step < last {
                let p = (base.0 + f64::from(step) * gx, base.1 - f64::from(step) * gy);
                step += 1;
                if p.0 <= w && p.1 >= 0.0 && !taken(p) && !places.iter().any(|q| geom::distance(*q, p) < TAKEN) {
                    chosen = p;
                    break;
                }
            }
            places.push(chosen);
        }
        places
    }
}
