//! The name's block of an org chart card grows down from its top, so that a name in a larger size, of two lines or beside a picture never reaches into the title above it:
//! the words of the two never cross, the top of the name's block stays, what is too long even for the card
//! runs over its foot only, and the rule some families draw under the name stays under it. The block of a Staff card's one line has no end at the foot: it grows as far as its
//! words need, over the bar or the line a family draws there. A card at its first size with a name of one line reads as before.

use std::time::Instant;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group::{self, Part};
use serde_json::json;

use crate::draw::relayout::org_cards::{
    FAMILIES, KINDS, RULED, Rect, TOUCH, at_of, block_of, box_of, fit, held, inside, number, overlap, png_file, staff_line, wizard,
};
use crate::run;
use crate::support::native_common::Dir;

const SIZES: [f64; 4] = [8.0, 12.0, 14.0, 18.0];
const ONE_LINE: &str = "Ann";
const WRAPS: &str = "Alexandra Featherstonehaugh";
const TWO_LINES: &str = "Alexandra\nFeatherstonehaugh";
const TITLE: &str = "Head of Engineering";
const DEPARTMENT: &str = "Platform";

/// The room between the name's line and the rule under it, a share of the card's height.
const RULE_GAP: f64 = 0.02;

/// Far past any card: where words that run over a block's edge can reach.
const FAR: f64 = 1.0e3;

/// The cards of the narrow columns beside a picture, where a long name wraps.
const NARROW: [(&str, &[&str]); 4] = [
    ("shaded", &["executive", "manager", "position", "consultant"]),
    ("tab", &["executive", "manager", "position", "assistant", "consultant", "staff"]),
    ("spacious", &["executive", "position", "assistant"]),
    ("underline", &["executive", "manager", "position", "consultant", "staff"]),
];

/// Where the words of a card stand: the title's home and the name's home (the Staff's one line is its name's), and the top of the name's block on the page.
#[derive(Debug, Clone, Copy)]
struct Card {
    id: u32,
    title: Option<u32>,
    name: u32,
    top: f64,
}

fn card(d: &Document, id: u32) -> Card {
    let parts = org_group::parts(d, &at_of(d, id));
    let name = parts.name().map_or(id, |m| m.id);
    // The title's home is the `title` member (Compact) or the group, except on the Staff, whose group holds the name.
    let title = parts.title().map(|m| m.id).or_else(|| parts.name().map(|_| id));
    Card { id, title, name, top: block_of(d, name).3 }
}

/// Where the words of shape `id` reach: its block, and past the edge they spill over (`VerticalAlign` 0: the foot; 2: the head; 1: both).
fn words_box(d: &Document, id: u32) -> Rect {
    let block = block_of(d, id);
    if !fit(d, id).0 {
        return block;
    }
    match held(d, id, "VerticalAlign").unwrap_or(1.0) {
        v if v < 0.5 => (block.0, block.1 - FAR, block.2, block.3),
        v if v > 1.5 => (block.0, block.1, block.2, block.3 + FAR),
        _ => (block.0, block.1 - FAR, block.2, block.3 + FAR),
    }
}

/// What is wrong with the words of one card of `family`; an empty list when nothing is. `picture` says whether it shows a picture.
fn faults(d: &Document, c: Card, family: &str, picture: bool) -> Vec<String> {
    let mut out = Vec::new();
    let name = words_box(d, c.name);
    let top = block_of(d, c.name).3;
    if (top - c.top).abs() > 1.0e-6 {
        out.push(format!("the top of the name's block moved from {:.4} to {top:.4}", c.top));
    }
    if fit(d, c.name).0 && held(d, c.name, "VerticalAlign").unwrap_or(1.0) > 0.5 {
        out.push("a name too long for its block does not run over the foot alone".to_owned());
    }
    if let Some(title) = c.title {
        if fit(d, title).0 && held(d, title, "VerticalAlign").unwrap_or(1.0) < 1.5 {
            out.push("a title too long for its block does not run over the head alone".to_owned());
        }
        if overlap(words_box(d, title), name) {
            out.push(format!("the title's words {:.3?} and the name's {name:.3?} cross", words_box(d, title)));
        }
    }
    let card = box_of(d, c.id);
    // A Staff's one line grows over what stands still at the foot of its card, which is clear of its first line. A rule under the name moves down with it, so it is clear of the whole block.
    let own = if c.title.is_none() && !RULED.contains(&family) { staff_line(d, c.name) } else { block_of(d, c.name) };
    let blocks: Vec<Rect> = std::iter::once(own).chain(c.title.map(|t| block_of(d, t))).collect();
    for member in &org_group::parts(d, &at_of(d, c.id)).members {
        let deco = box_of(d, member.id);
        let drawn = deco.2 - deco.0 > TOUCH && deco.3 - deco.1 > TOUCH && !inside(card, deco);
        match member.part {
            Part::Look if drawn && blocks.iter().any(|block| overlap(deco, *block)) => {
                out.push(format!("a look member {deco:.3?} crosses a block of words {blocks:.3?}"));
            }
            Part::Frame if picture && drawn && overlap(deco, name) => {
                out.push(format!("the frame {deco:.3?} covers the name's words {name:.3?}"));
            }
            _ => {}
        }
    }
    out
}

/// Every card of `cards`, all of `family`, each fault named by the case.
fn all_faults(d: &Document, cards: &[Card], family: &str, picture: bool, case: &str) -> Vec<String> {
    cards.iter().flat_map(|c| faults(d, *c, family, picture).into_iter().map(move |f| format!("{case} card {}: {f}", c.id))).collect()
}

/// A new page of `units` in `family` with a card of each of `kinds` → the session and the cards, each at its first size.
#[expect(clippy::cast_precision_loss, reason = "the cards of a page are a few whole numbers, exact in f64")]
fn dropped(family: &str, units: &str, kinds: &[&str]) -> (Session, Vec<Card>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "orgchart.change_family", json!({"family": family, "page": 1}));
    let k = if units == "metric" { 25.4 } else { 1.0 };
    let stencil = if family == "outline" { "orgchart".to_owned() } else { format!("orgchart-{family}") };
    let ids: Vec<u32> = kinds
        .iter()
        .filter(|kind| family != "compact" || **kind != "position")
        .enumerate()
        .map(|(n, kind)| {
            let (x, y) = (2.5 + 3.5 * (n % 3) as f64, 9.0 - 2.4 * (n / 3) as f64);
            let answer = run(&mut s, "shape.drop", json!({"master": format!("{stencil}.{kind}"), "page": 1, "x": x * k, "y": y * k}));
            u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
        })
        .collect();
    let d = s.document().unwrap();
    let cards = ids.iter().map(|id| card(d, *id)).collect();
    (s, cards)
}

/// Sets the Shape Data row `row` of card `id`, where it has one (a Compact card holds no data).
fn set_data(s: &mut Session, id: u32, row: &str, value: &str) {
    let has = run(s, "shapedata.list", json!({"id": id}))["fields"].as_array().is_some_and(|f| f.iter().any(|f| f["row"] == row));
    if has {
        run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
}

/// Gives each card a title of two lines (the title and the department) where it holds data, or types it on its `title` member.
fn title_cards(s: &mut Session, cards: &[Card]) {
    for c in cards {
        set_data(s, c.id, "Title", TITLE);
        set_data(s, c.id, "Department", DEPARTMENT);
        if let Some(title) = c.title.filter(|title| *title != c.id) {
            run(s, "shape.set_text", json!({"id": title, "text": TITLE}));
        }
    }
}

/// Names each card `name`: in the data, or, for two lines and for a Compact card, typed on the name's home.
fn name_cards(s: &mut Session, cards: &[Card], name: &str) {
    for c in cards {
        if name == TWO_LINES || c.title.is_some_and(|t| t != c.id) {
            run(s, "shape.set_text", json!({"id": c.name, "text": name}));
        } else {
            set_data(s, c.id, "Name", name);
        }
    }
}

fn give_pictures(s: &mut Session, cards: &[Card], png: &str) {
    for c in cards {
        run(s, "orgchart.picture_set", json!({"id": c.id, "path": png}));
    }
}

#[test]
fn at_every_size_with_one_or_two_lines_the_name_and_the_title_never_cross_and_the_rule_stays_under_the_name() {
    let dir = Dir::new();
    let png = png_file(&dir, "face.png", 40, 60);
    let mut all = Vec::new();
    for family in FAMILIES {
        for units in ["us", "metric"] {
            for picture in [false, true] {
                if picture && family == "compact" {
                    continue;
                }
                let (mut s, cards) = dropped(family, units, &KINDS);
                if picture {
                    give_pictures(&mut s, &cards, &png);
                }
                title_cards(&mut s, &cards);
                let ids: Vec<u32> = cards.iter().map(|c| c.id).collect();
                for name in [ONE_LINE, WRAPS, TWO_LINES] {
                    name_cards(&mut s, &cards, name);
                    for size in SIZES {
                        run(&mut s, "text.format", json!({"ids": ids, "size": size}));
                        let case = format!("{family} {units} picture={picture} {size} pt {name:?}");
                        all.extend(all_faults(s.document().unwrap(), &cards, family, picture, &case));
                    }
                }
            }
        }
    }
    assert!(all.is_empty(), "{} faults, the first:\n{}", all.len(), all.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_long_name_beside_a_picture_is_off_the_title_at_the_size_of_the_drop() {
    let dir = Dir::new();
    let png = png_file(&dir, "face.png", 40, 60);
    let mut all = Vec::new();
    for units in ["us", "metric"] {
        for (family, kinds) in NARROW {
            let (mut s, cards) = dropped(family, units, kinds);
            give_pictures(&mut s, &cards, &png);
            title_cards(&mut s, &cards);
            name_cards(&mut s, &cards, WRAPS);
            all.extend(all_faults(s.document().unwrap(), &cards, family, true, &format!("{family} {units}")));
        }
    }
    assert!(all.is_empty(), "{} faults:\n{}", all.len(), all.join("\n"));
}

#[test]
fn a_name_that_fits_above_the_foot_is_held_by_its_block_at_twelve_points() {
    for family in ["outline", "shaded", "side-bar", "split"] {
        let (mut s, cards) = dropped(family, "us", &["executive"]);
        name_cards(&mut s, &cards, ONE_LINE);
        run(&mut s, "text.format", json!({"ids": [cards[0].id], "size": 12.0}));
        let d = s.document().unwrap();
        assert!(!fit(d, cards[0].name).0, "{family}: the name runs over its block");
        let at = block_of(d, cards[0].name);
        assert!(at.3 - at.1 > 0.19, "{family}: the block is as tall as a 12 pt line: {at:?}");
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// The cells of a name of one line at the first size are the ones of the card as it was: the block is the member's box, one line tall. In the ten families the name's words stand at the top
/// of that block, which is its middle.
fn assert_as_before(d: &Document, family: &str, c: Card, compact: bool) {
    let what = format!("{family} card {}", c.id);
    let named = !compact && c.title.is_some();
    for home in std::iter::once(c.name).chain(c.title.filter(|t| *t != c.id)) {
        let want = if named && home == c.name { 0.0 } else { 1.0 };
        assert!(near(held(d, home, "VerticalAlign").unwrap_or(1.0), want), "{what}: the words stand at {want} in their block");
    }
    if compact {
        return;
    }
    let card = box_of(d, c.id);
    let (h, w) = (card.3 - card.1, card.2 - card.0);
    let rule = org_group::parts(d, &at_of(d, c.id)).members.iter().find(|m| m.part == Part::Look).map(|m| box_of(d, m.id));
    if c.title.is_some() {
        let (height, line) = (number(d, c.name, "Height"), (8.0 * 1.2 / 72.0f64).min(h / 3.0));
        assert!(near(height, line), "{what}: the name's share is one line: {height} on {h} x {w}");
        for (cell, want) in [("TxtHeight", height), ("TxtPinY", height * 0.5), ("TxtLocPinY", height * 0.5)] {
            assert!(near(held(d, c.name, cell).unwrap(), want), "{what}: {cell} is {:?}, not {want}", held(d, c.name, cell));
        }
    } else {
        let line = (6.0 * 1.2 / 72.0f64).min(h);
        assert!(near(number(d, c.id, "TxtHeight"), line), "{what}: the Staff's share is one line of 6 pt");
    }
    if let Some(rule) = rule.filter(|_| RULED.contains(&family)) {
        let under = block_of(d, c.name).1 - RULE_GAP * h;
        assert!((rule.3 - under).abs() < 1.0e-6, "{what}: the rule's top {} stands {RULE_GAP} of the card under the name {under}", rule.3);
    }
}

#[test]
fn at_the_first_size_a_name_of_one_line_reads_as_before_in_every_family_and_both_units() {
    for family in FAMILIES {
        for units in ["us", "metric"] {
            let (mut s, cards) = dropped(family, units, &KINDS);
            for c in &cards {
                set_data(&mut s, c.id, "Name", ONE_LINE);
            }
            let d = s.document().unwrap();
            for c in cards {
                assert_as_before(d, family, c, family == "compact");
            }
        }
    }
}

/// The time of one change of a name in a chart of 1,000 positions: `--run-ignored only`, with `--no-capture`.
#[test]
#[ignore = "it prints a time: the cost of the rule that follows the name"]
fn one_name_change_in_a_chart_of_a_thousand_positions_takes() {
    let dir = Dir::new();
    let mut csv = String::from("ID,Manager,Name,Title\n1,,Person 1,Director\n");
    // The wizard takes 512 rows: the positions of 500 are duplicated to make 1,000.
    for n in 2..=500 {
        csv.push_str(&format!("{n},{},Person {n},Engineer\n", (n - 2) / 5 + 1));
    }
    let path = dir.write("thousand.csv", csv.as_bytes());
    let mut s = wizard("us", &path);
    let d = s.document().unwrap();
    let ids: Vec<u32> =
        d.page(1).unwrap().shapes.iter().filter(|shape| !org_group::parts(d, &at_of(d, shape.id)).members.is_empty()).map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 500);
    run(&mut s, "shape.duplicate", json!({"ids": ids, "dx": 40.0, "dy": 0.0}));
    let id = ids[0];
    let mut times = Vec::new();
    for round in 0..15 {
        let started = Instant::now();
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": format!("A name of round {round} long enough to wrap")}));
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("one name change in a chart of 1,000 positions, ms: {times:.2?}, median {:.2}", times[times.len() / 2]);
}
