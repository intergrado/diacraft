//! **Over every built-in master: a dropped shape shows the values of its fields**. Each master is put into an empty drawing by its gesture, with the clock pinned, and
//! where its shapes hold a field, `text.update_fields` finds nothing to change: every field already shows what its formula gives, empty only where the formula gives nothing.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use serde_json::json;

use crate::stencil::drop_sizes::{Page, blank, put};

macro_rules! shards {
    ($($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_shard($n);
            }
        )*
    };
}

shards!(drop_fields_0 => 0, drop_fields_1 => 1, drop_fields_2 => 2, drop_fields_3 => 3, drop_fields_4 => 4, drop_fields_5 => 5, drop_fields_6 => 6, drop_fields_7 => 7);

/// The shards, run beside each other.
const SHARDS: usize = 8;

/// 2030-04-05 12:00 UTC.
const NOW: i64 = 1_901_620_800;

/// Whether a shape of `list`, or of what is inside it, shows a field.
fn holds_field(d: &Document, page: u32, list: &ShapeList, ids: &BTreeSet<u32>) -> bool {
    let cells = Worked::new(d);
    let mut work: Vec<(&Shape, usize)> = list.iter().filter(|s| ids.contains(&s.id)).map(|s| (&**s, 1)).collect();
    while let Some((shape, depth)) = work.pop() {
        let Some(at) = d.find_shape(Owner::Page(page), shape.id) else { continue };
        if shown_parts_with(&cells, &at).iter().any(|p| matches!(p, TextPart::Fld { .. })) {
            return true;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(shape.children.iter().map(|c| (&**c, depth + 1)));
        }
    }
    false
}

/// The built-in masters by the stencil their id names, as `shape.drop` takes them.
fn by_stencil() -> BTreeMap<&'static str, Vec<&'static MasterSpec>> {
    let mut out: BTreeMap<&'static str, Vec<&'static MasterSpec>> = BTreeMap::new();
    for master in all_masters() {
        out.entry(master.id.split_once('.').map_or(master.id, |(stencil, _)| stencil)).or_default().push(master);
    }
    out
}

fn check_shard(shard: usize) {
    let mut wrong = Vec::new();
    for (stencil, masters) in by_stencil().into_iter().enumerate().filter(|(i, _)| i % SHARDS == shard).map(|(_, s)| s) {
        let mut s = blank(Page::Metric);
        s.pin_clock(Some(NOW));
        s.pin_zone(None);
        for master in masters {
            // A master that refuses the drop, or that fills a shape, is held by `drop_sizes`: it makes no field of its own.
            let Ok(made) = put(&mut s, stencil, master.id) else { continue };
            let page = s.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).unwrap();
            let doc = s.document().unwrap();
            let shapes = &doc.page(page).unwrap().shapes;
            let new: BTreeSet<u32> = shapes.iter().map(|s| s.id).filter(|id| !made.before.contains(id)).collect();
            if holds_field(doc, page, shapes, &new) {
                let answer = s.execute("text.update_fields", &json!({"page": page})).unwrap_or_else(|e| panic!("update_fields: {e}"));
                if answer["updated"] != 0 {
                    wrong.push(format!("{stencil}\t{}\t{} fields were left as they were", master.id, answer["updated"]));
                }
            }
            while s.history().is_some_and(|h| h.undo_len() > 0) {
                s.execute("edit.undo", &json!({})).unwrap_or_else(|e| panic!("edit.undo after {}: {e}", master.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{} masters show a stale field:\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
