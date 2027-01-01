//! **Within the range nothing changes**: the sweep of one stencil over pages at scales within the range of eight of its masters.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_calc::{Budget, EvalOptions, Scope, commit_in};
use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::stencil::find_stencil;
use serde_json::json;

use super::real_size::times_at;
use super::{
    drop_at, drop_on, ends_on_page, first_page, follows_its_words, is_routed, lengths_of, master_scale, near, of_the_path, on_blank_page, own_scale,
    page_at, stencil_lengths,
};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;

const WITHIN: [f64; 5] = [2.0, 4.0, 8.0, 0.5, 0.125];

/// By stencil, how many lengths over the five scales differ from the drop at 1:1 and are held against a carried drop instead: a change that sends more of them that way is seen here.
/// A stencil that is not listed has none. The Activity box of IDEF0 and the Notes of UML are here because they are as high as their words need on a page to scale.
const CARRIED: &[(&str, usize)] = &[
    ("alarm-access-control", 94),
    ("appliances", 150),
    ("appliances-classic", 170),
    ("bath-kitchen", 188),
    ("bath-kitchen-classic", 146),
    ("blocks", 22),
    ("bpmn", 411),
    ("building-core", 218),
    ("building-core-classic", 258),
    ("cabinets", 162),
    ("cabinets-classic", 182),
    ("callouts", 102),
    ("crime-scene-evidence", 636),
    ("crime-scene-indoor", 400),
    ("crime-scene-outdoor", 118),
    ("cubicles", 144),
    ("cubicles-classic", 120),
    ("directional-map-3d", 54),
    ("ee-fundamental-items-classic", 4),
    ("ee-transmission-paths", 6),
    ("electrical-telecom", 274),
    ("enterprise-application", 6),
    ("furniture", 236),
    ("furniture-classic", 190),
    ("garden-accessories", 178),
    ("garden-accessories-classic", 110),
    ("hvac-controls", 180),
    ("hvac-controls-equipment", 176),
    ("hvac-ductwork", 130),
    ("hvac-equipment", 168),
    ("idef0", 186),
    ("initiation-annunciation", 78),
    ("irrigation", 45),
    ("it-service", 190),
    ("landmark-shapes", 542),
    ("marketing", 4),
    ("metro-shapes", 22),
    ("network-3d", 4),
    ("office-accessories", 334),
    ("office-accessories-classic", 100),
    ("office-equipment", 210),
    ("office-equipment-classic", 186),
    ("office-furniture", 278),
    ("office-furniture-classic", 142),
    ("orgchart", 122),
    ("orgchart-compact", 108),
    ("orgchart-raised", 122),
    ("orgchart-round", 122),
    ("orgchart-shaded", 122),
    ("orgchart-side-bar", 122),
    ("orgchart-spacious", 122),
    ("orgchart-split", 123),
    ("orgchart-stack", 123),
    ("orgchart-tab", 123),
    ("orgchart-underline", 123),
    ("parking-roads", 88),
    ("parking-roads-classic", 41),
    ("pipes-1", 30),
    ("pipes-2", 12),
    ("planting", 288),
    ("planting-classic", 500),
    ("plumbing", 142),
    ("points-of-interest", 900),
    ("points-of-interest-classic", 612),
    ("recreation-shapes", 168),
    ("registers-grills-diffusers", 60),
    ("road-shapes", 62),
    ("shop-floor-machines", 246),
    ("shop-floor-storage", 236),
    ("site-accessories", 414),
    ("site-accessories-classic", 322),
    ("space-plan-resources", 44),
    ("sport-fields-recreation", 270),
    ("sport-fields-recreation-classic", 226),
    ("timeline", 9),
    ("transportation-shapes", 278),
    ("uml-activity", 15),
    ("uml-class", 252),
    ("uml-component", 35),
    ("uml-deployment", 35),
    ("uml-sequence", 2),
    ("uml-state", 15),
    ("valves-1", 198),
    ("valves-2", 6),
    ("vehicles", 294),
    ("vehicles-classic", 282),
    ("video-surveillance", 124),
    ("walls-doors-windows", 180),
    ("walls-shell-structure", 629),
    ("warehouse-shipping", 98),
    ("web-site-map", 231),
    ("work-flow-diagram", 760),
    ("workflow-departments", 1075),
    ("workflow-departments-3d", 1050),
    ("workflow-objects", 625),
    ("workflow-objects-3d", 625),
    ("workflow-stages-steps", 60),
    ("workflow-steps", 550),
    ("workflow-steps-3d", 350),
];

/// Two other sets of words, written into every shape of a drop, locked or not: three long lines far larger than a master's, and one letter far smaller with no margins. A cell that
/// one of the two moves is one that words drive. Both, for a block that holds its words between a floor and a ceiling is moved by one of them only.
const OTHER_WORDS: [(&str, &[(&str, &str)]); 2] = [
    ("WWWWWWWWWWWWWWWWWWWWWWWW\nWWWW\nWWWW", &[("LockTextEdit", "0"), ("Char.Size", "1000 pt")]),
    ("W", &[("LockTextEdit", "0"), ("Char.Size", "0.5 pt"), ("TopMargin", "0 pt"), ("BottomMargin", "0 pt")]),
];

/// The shape `id` of the first page and every shape below it.
fn shapes_of(d: &Document, id: u32) -> Vec<u32> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap_or_else(|| panic!("no shape {id}"));
    let top = d.shape(&at).unwrap_or_else(|| panic!("no shape {id}"));
    std::iter::once(id).chain(top.children.walk().map(|(shape, _)| shape.id)).collect()
}

/// The lengths of the shape `id` of `s` once its page is worked out again from start to end.
fn worked_out(s: &Session, id: u32, what: &str) -> BTreeMap<String, f64> {
    let mut d = doc(s).clone();
    let report = commit_in(&mut d, &Budget::default(), EvalOptions::default(), Scope::Page(first_page(doc(s))));
    assert!(!report.budget_exhausted, "{what}: working it out again spent its budget");
    lengths_of(&d, id)
}

/// The lengths of a drop of `id` at its master's own scale whose page is then set to `k` times that scale and worked out again: what measures words or reads the page gives what it
/// gives on that page, and every other length is the master's. With them, the lengths of the same drop with each of [`OTHER_WORDS`] in every shape.
fn carried_lengths(id: &str, k: f64) -> (BTreeMap<String, f64>, Vec<BTreeMap<String, f64>>) {
    let (mut s, dropped, own) = if on_blank_page(id) {
        let own = own_scale(id);
        let mut s = page_at(own);
        let dropped = drop_on(&mut s, id);
        (s, dropped, own)
    } else {
        let (s, dropped) = drop_at(1.0, id);
        let own = master_scale(doc(&s), &dropped);
        (s, dropped, own)
    };
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": k * own}));
    let top = id_of(&dropped);
    let what = format!("{id} carried to 1:{k}");
    let carried = worked_out(&s, top, &what);
    let reworded = OTHER_WORDS.map(|(text, cells)| {
        for shape in shapes_of(doc(&s), top) {
            for (cell, formula) in cells {
                run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": cell, "formula": formula}));
            }
            // A shape that takes no words refuses them and keeps its own, in the other size.
            let _ = s.execute("shape.set_text", &json!({"page": 1, "id": shape, "text": text}));
        }
        worked_out(&s, top, &what)
    });
    (carried, reworded.into())
}

/// Takes out of `wrong` the lengths that are the ones of the carried drop ([`carried_lengths`]), and counts them. A pin is taken out only where words drive it (other words move it);
/// every other pin is held against the drop at 1:1.
pub(super) fn take_the_carried(id: &str, k: f64, wrong: &mut Vec<(&String, f64)>) -> usize {
    if wrong.is_empty() {
        return 0;
    }
    let (carried, reworded) = carried_lengths(id, k);
    let by_words = |name: &String| reworded.iter().any(|other| matches!((carried.get(name), other.get(name)), (Some(a), Some(b)) if !near(*a, *b)));
    let before = wrong.len();
    wrong.retain(|(name, n)| {
        let pin = name.ends_with("PinX") || name.ends_with("PinY");
        !(carried.get(*name).is_some_and(|one| near(*n, *one)) && (!pin || by_words(name)))
    });
    before - wrong.len()
}

/// One stencil: a drop at 1:2, 1:4, 1:8, 2:1 or 8:1 keeps the master's lengths in drawing units, which are the ones it has at 1:1. A length that measures words, or reads the page, is
/// the one the drop carried to that page gives ([`take_the_carried`]).
pub(super) fn sweep_within_range(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let (base, base_kept, _) = stencil_lengths(spec, 1.0, false);
    assert!(!base.is_empty() || !base_kept.is_empty(), "{stencil}: no master was measured at 1:1 and none keeps a least size");
    let mut failed: Vec<String> = Vec::new();
    let mut held = 0;
    for k in WITHIN {
        let (scaled, scaled_kept, _) = stencil_lengths(spec, k, false);
        let kept: BTreeSet<&str> = base_kept.union(&scaled_kept).copied().collect();
        let ids: BTreeSet<&str> = base.keys().copied().chain(scaled.keys().copied()).collect();
        for id in ids {
            if kept.contains(id) {
                continue;
            }
            // A classifier is as tall as its items, and a Member as tall as its words need on this page: its height follows the page's scale within the range
            // (`stencil::uml_class::tests` holds the sum). Crow's Foot's entities are lists too (Entity with Keys drops an Entity), and an attribute as tall as its words need (
            // `integration-tests/crates/engine/it/draw/container/crows_foot_lists.rs`).
            if matches!(
                id,
                "uml-class.class"
                    | "uml-class.interface"
                    | "uml-class.enumeration"
                    | "crows-foot.entity"
                    | "crows-foot.entity-with-attributes"
                    | "crows-foot.entity-with-keys"
                    | "crows-foot.attribute"
                    | "crows-foot.primary-key-attribute"
            ) {
                continue;
            }
            let (Some(want), Some(got)) = (base.get(id), scaled.get(id)) else {
                failed.push(format!(
                    "{id} at 1:{k}: {} at 1:1 and {} at the scale (a master whose drop stops making an instance at one scale)",
                    base.contains_key(id),
                    scaled.contains_key(id)
                ));
                continue;
            };
            let cells = |of: &BTreeMap<String, f64>| of.keys().filter(|name| !(is_routed(id) && of_the_path(name))).cloned().collect::<Vec<_>>();
            // What one of the master's lengths is on this page, in drawing units.
            let times = times_at(id, k);
            let mut wrong: Vec<(&String, f64)> = got
                .iter()
                .filter(|(name, _)| !(is_routed(id) && of_the_path(name) || follows_its_words(id, name) || ends_on_page(id, name)))
                .filter(|(name, n)| want.get(*name).is_some_and(|one| times.iter().all(|times| !near(**n, *one * times))))
                .map(|(name, n)| (name, *n))
                .collect();
            held += take_the_carried(id, k, &mut wrong);
            if cells(got) != cells(want) || !wrong.is_empty() {
                failed.push(format!("{id} at 1:{k}: {:?}", wrong.iter().take(3).map(|(name, n)| format!("{name}: {n}")).collect::<Vec<_>>()));
            }
        }
    }
    let expected = CARRIED.iter().find(|(name, _)| *name == stencil).map_or(0, |(_, n)| *n);
    assert!(
        failed.is_empty() && held == expected,
        "{stencil}: {} masters changed within the range, and {held} lengths are held against a carried drop, where {expected} were:\n{}",
        failed.len(),
        failed.join("\n")
    );
}
