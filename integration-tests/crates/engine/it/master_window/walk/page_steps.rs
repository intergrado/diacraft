//! The steps of a walk on the pages: drop a master, change an instance by hand, copy one and paste it on the second page.

use serde_json::json;

use super::Walk;
use super::reads::{look_of, master_look};
use diacraft_doc::Owner;

impl Walk {
    /// A drop of a master of the drawing, the same one again now and then.
    pub(super) fn drop_master(&mut self) {
        let doc = self.drawing();
        let masters: Vec<u32> = doc.masters.iter().filter(|master| master.shapes.iter().any(|shape| !shape.del)).map(|master| master.id).collect();
        let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
        let target = self.drawing_target();
        let again = self.last_drop.filter(|last| masters.contains(last) && self.below(3) == 0);
        let Some(chosen) = again.or_else(|| self.pick(masters.len()).and_then(|i| masters.get(i).copied())) else {
            self.command(target, "shape.drop", json!({"stencil": "document", "master": "NoSuchMaster", "page": 1, "x": 1.0, "y": 1.0}));
            return;
        };
        self.last_drop = Some(chosen);
        let Some(page) = self.pick(pages.len()).and_then(|i| pages.get(i).copied()) else {
            return;
        };
        let x = 0.5 + (self.below(80) as f64) / 10.0;
        let y = 0.5 + (self.below(60) as f64) / 10.0;
        self.command(target, "shape.drop", json!({"stencil": "document", "master": chosen, "page": page, "x": x, "y": y}));
    }

    /// Size, words or fill of an instance, to values no master holds.
    pub(super) fn change_instance(&mut self) {
        let doc = self.drawing();
        let mut instances: Vec<(u32, u32, u32)> = Vec::new();
        for page in doc.pages.iter() {
            let tops = page.shapes.iter().filter(|shape| !shape.del);
            instances.extend(tops.filter_map(|shape| shape.master.map(|master| (page.id, shape.id, master))));
        }
        let target = self.drawing_target();
        let Some((page, id, master)) = self.pick(instances.len()).and_then(|i| instances.get(i).copied()) else {
            self.command(target, "shape.set_text", json!({"page": self.first_page(), "id": 999_999, "text": "no shape"}));
            return;
        };
        let current = doc.find_shape(Owner::Page(page), id).map(|at| look_of(&doc, &at));
        let master_look = master_look(&doc, master);
        match self.below(3) {
            0 => {
                let base_width = master_look.as_ref().and_then(|l| l.width).or_else(|| current.as_ref().and_then(|l| l.width)).unwrap_or(2.0);
                let base_height = master_look.as_ref().and_then(|l| l.height).or_else(|| current.as_ref().and_then(|l| l.height)).unwrap_or(1.0);
                let width = base_width + 0.123456 + (self.below(9) as f64) * 0.0001;
                let height = base_height + 0.123456 + (self.below(9) as f64) * 0.0001;
                self.command(target, "shape.size", json!({"page": page, "ids": [id], "width": width, "height": height}));
            }
            1 => {
                let text = format!("hand-{}-{}", self.seed, self.step);
                self.command(target, "shape.set_text", json!({"page": page, "id": id, "text": text}));
            }
            _ => {
                let held = [master_look.as_ref().and_then(|l| l.fill), current.as_ref().and_then(|l| l.fill)].map(|v| v.map(|v| v.round() as i64));
                let choices: Vec<i64> = [2_i64, 4, 6, 8].into_iter().filter(|v| !held.contains(&Some(*v))).collect();
                let fill = self.pick(choices.len()).and_then(|i| choices.get(i).copied()).unwrap_or(2);
                self.command(target, "sheet.set_cell", json!({"page": page, "id": id, "cell": "FillForegnd", "formula": fill.to_string()}));
            }
        }
    }

    /// Copies an instance, or any shape when a drawing has no instance.
    pub(super) fn copy_instance(&mut self) {
        let doc = self.drawing();
        let mut instances: Vec<(u32, u32)> = Vec::new();
        let mut shapes: Vec<(u32, u32)> = Vec::new();
        for page in doc.pages.iter() {
            for shape in page.shapes.iter().filter(|shape| !shape.del) {
                shapes.push((page.id, shape.id));
                if shape.master.is_some() {
                    instances.push((page.id, shape.id));
                }
            }
        }
        let pool = if instances.is_empty() { shapes } else { instances };
        let target = self.drawing_target();
        match self.pick(pool.len()).and_then(|i| pool.get(i).copied()) {
            Some((page, id)) => self.command(target, "edit.copy", json!({"page": page, "ids": [id]})),
            None => self.command(target, "edit.copy", json!({"page": self.first_page(), "ids": []})),
        };
    }

    /// A paste on the second page, of what was copied last or of an instance copied now.
    pub(super) fn paste_instance(&mut self) {
        if self.coin() {
            self.copy_instance();
        }
        let doc = self.drawing();
        let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
        let page = pages.get(1).copied().unwrap_or_else(|| self.first_page());
        let x = 1.0 + (self.below(70) as f64) / 10.0;
        let y = 1.0 + (self.below(50) as f64) / 10.0;
        let target = self.drawing_target();
        self.command(target, "edit.paste", json!({"page": page, "x": x, "y": y}));
    }
}
