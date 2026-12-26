//! A drawing that an earlier version saved, whose structures hold DiaCraft's own colours alone: opening it changes nothing, and the next theme chosen for its page colours them.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, RowKey, Shape, ShapeList, Value};
use diacraft_engine::Session;
use diacraft_engine::formatting::Rgb;
use serde_json::json;

use super::{BAR, EDGE, INK, Page, RED, assert_plain, doc, look, of, rule};
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

/// The colour that is the default of a call of the theme on a part of a structure.
fn default_of(cell: &Cell) -> Option<Rgb> {
    let text = cell.formula.text()?.strip_prefix("THEMEVAL(\"")?;
    let (_, rest) = text.split_once("\",RGB(")?;
    let numbers: Vec<u8> = rest.strip_suffix("))")?.split(',').map(|n| n.parse().unwrap()).collect();
    Some(Rgb(numbers[0], numbers[1], numbers[2]))
}

/// The shape as an earlier version wrote it: the colours alone in place of the calls, and no Quick Style numbers but those of a card, which had the first of each. → whether it or a member held a call.
fn earlier(shape: &mut Shape) -> bool {
    let words = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let mut asked = false;
    {
        let mut sheet = shape.counted_sheet();
        for addr in ["LineColor", "FillForegnd"].map(CellAddr::direct).into_iter().chain([words]) {
            let Lookup::Found(cell) = sheet.sheet.lookup(&addr) else { continue };
            let Some(own) = default_of(cell) else { continue };
            asked = true;
            sheet.set_cell(&addr, Cell::with_formula(&own.formula(), Some(Value::from_text(&own.hex())))).unwrap();
        }
        let numbers: Vec<String> =
            sheet.sheet.cells.keys().map(|name| name.as_str().to_owned()).filter(|name| name.starts_with("QuickStyle")).collect();
        for name in numbers.iter().filter(|_| asked) {
            sheet.remove_cell(&CellAddr::direct(name));
        }
    }
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    for member in &mut members {
        asked |= earlier(Arc::make_mut(member));
    }
    if !members.is_empty() {
        shape.edit_members(|list| *list = ShapeList::from_vec(members));
    }
    asked
}

/// Takes the saved results of the colours that an instance inherits off it and its members: what a theme answered for the calls of a later version.
fn forget(shape: &mut Shape) {
    {
        let mut sheet = shape.counted_sheet();
        for addr in ["LineColor", "FillForegnd"].map(CellAddr::direct) {
            if matches!(sheet.sheet.lookup(&addr), Lookup::Found(cell) if matches!(cell.formula, FormulaSlot::Inherit)) {
                sheet.remove_cell(&addr);
            }
        }
    }
    let mut members: Vec<Arc<Shape>> = shape.children.iter().cloned().collect();
    members.iter_mut().for_each(|member| forget(Arc::make_mut(member)));
    if !members.is_empty() {
        shape.edit_members(|list| *list = ShapeList::from_vec(members));
    }
}

/// The drawing of `p` as an earlier version saved it, on its page and in its masters.
fn from_an_earlier_version(p: &mut Page) {
    p.s.edit("test: an earlier version", |d: &mut Document| {
        with_the_colours_of_an_earlier_version(d);
        Ok(())
    })
    .unwrap();
}

/// Makes every structure of `d` as an earlier version wrote it, on its pages and in its masters: with DiaCraft's own colours alone.
pub(crate) fn with_the_colours_of_an_earlier_version(d: &mut Document) {
    let mut masters: BTreeSet<u32> = BTreeSet::new();
    for at in 0..d.masters.len() {
        let master = Arc::make_mut(d.masters.get_mut(at).unwrap());
        let mut shapes: Vec<Arc<Shape>> = master.shapes.iter().cloned().collect();
        for shape in &mut shapes {
            if earlier(Arc::make_mut(shape)) {
                masters.insert(master.id);
            }
        }
        master.shapes = ShapeList::from_vec(shapes);
    }
    for at in 0..d.pages.len() {
        let page = Arc::make_mut(d.pages.get_mut(at).unwrap());
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        for shape in &mut shapes {
            let shape = Arc::make_mut(shape);
            earlier(shape);
            if shape.master.is_some_and(|master| masters.contains(&master)) {
                forget(shape);
            }
        }
        page.shapes = ShapeList::from_vec(shapes);
    }
}

/// The colours of the parts whose earlier look this test can write: a container, the frame and the lanes of a flowchart, a card with its rule and a Cloud Group.
fn assert_taken(p: &mut Page, what: &str) {
    let [first, second, third] = p.beside;
    for id in [p.container, p.tinted, p.frame, p.lanes[0], p.lanes[1], p.cards[1]] {
        assert_eq!(of(&mut p.s, id, "line"), of(&mut p.s, third, "line"), "{what}: the edge of {id}");
    }
    for id in [p.frame, p.lanes[0], p.lanes[1]] {
        assert_eq!(of(&mut p.s, id, "fill"), of(&mut p.s, third, "fill"), "{what}: the heading of {id}");
    }
    let rule = rule(&p.s, p.cards[0]);
    assert_eq!(of(&mut p.s, rule, "fill"), of(&mut p.s, second, "line"), "{what}: the rule of the executive");
    assert_eq!(of(&mut p.s, p.group, "line"), of(&mut p.s, first, "line"), "{what}: the edge of a Cloud Group");
    check_session(&p.s).unwrap();
}

/// Opened it is as it was saved; the next theme colours what holds DiaCraft's colours, in the one step of the theme, and a colour that a person chose stays.
#[test]
fn an_older_drawing_is_as_it_was_until_a_theme_is_chosen_which_colours_its_structures() {
    let dir = Dir::new();
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    let hand = rule(&p.s, p.cards[2]);
    run(&mut p.s, "shape.format", json!({"ids": [p.lanes[1], hand], "fill": RED}));
    run(&mut p.s, "file.save_as", json!({"path": dir.path("older.diacraft")}));
    run(&mut p.s, "file.open", json!({"path": dir.path("older.diacraft")}));
    let opened = snapshot(&p.s);
    run(&mut p.s, "shape.move", json!({"ids": [p.beside[0]], "dx": 0.5, "dy": 0.0}));
    assert_eq!([of(&mut p.s, p.container, "line"), of(&mut p.s, p.lanes[0], "line"), of(&mut p.s, p.lanes[0], "fill")], [INK, EDGE, BAR]);
    run(&mut p.s, "edit.undo", json!({}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(snapshot(&p.s).undo_steps, opened.undo_steps + 1);
    assert_eq!([of(&mut p.s, p.lanes[1], "fill"), of(&mut p.s, hand, "fill")], [RED, RED], "a person's colours");
    p.lanes[1] = p.lanes[0];
    assert_taken(&mut p, "the next theme");
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    assert_taken(&mut p, "and the one after it");
    run(&mut p.s, "theme.apply", json!({"theme": "none"}));
    assert_eq!([of(&mut p.s, p.container, "line"), of(&mut p.s, p.lanes[0], "line"), of(&mut p.s, p.lanes[0], "fill")], [INK, EDGE, BAR]);
    for _ in 0..3 {
        run(&mut p.s, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&p.s).document, opened.document, "undo gives the older drawing back");
}

/// An `.odg` holds the colours of an instance on the shape itself. Those of DiaCraft become the call there too, and another one stays.
#[test]
fn an_older_card_and_cloud_group_of_an_odg_take_the_theme() {
    let mut fresh = Page::new();
    run(&mut fresh.s, "theme.apply", json!({"theme": "tidepool"}));
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    run(&mut p.s, "shape.format", json!({"ids": [p.cards[0]], "line": RED}));
    let dir = Dir::new();
    run(&mut p.s, "file.save_as", json!({"path": dir.path("older.odg")}));
    run(&mut p.s, "file.open", json!({"path": dir.path("older.odg")}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    for (id, key) in [(p.group, "line"), (p.group, "fill"), (p.cards[1], "line"), (p.cards[2], "line")] {
        assert_eq!(of(&mut p.s, id, key), of(&mut fresh.s, id, key), "the {key} of {id}");
    }
    assert_eq!(of(&mut p.s, p.cards[0], "line"), RED);
}

/// A colour that a person picks once a theme has reached the part stays, also the one that DiaCraft gives it: the part is asked once.
#[test]
fn a_part_of_an_older_drawing_is_asked_once() {
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut p.s, "shape.format", json!({"ids": [p.lanes[0]], "fill": BAR}));
    run(&mut p.s, "shape.format", json!({"ids": [p.container], "line": INK}));
    run(&mut p.s, "theme.apply", json!({"theme": "cinderglow"}));
    assert_eq!([of(&mut p.s, p.lanes[0], "fill"), of(&mut p.s, p.container, "line")], [BAR, INK]);
}

/// A lane put into an older flowchart that no theme has reached looks as the lanes beside it, on a page with a theme too, and takes the next theme with them.
#[test]
fn a_new_lane_in_an_older_flowchart_looks_as_the_lanes_beside_it() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    // (The phases of an earlier version have a look of their own, which the unit tests of the outline hold.)
    let ids = [p.phases.clone(), vec![p.lists[1]]].concat();
    run(&mut p.s, "shape.delete", json!({"ids": ids}));
    from_an_earlier_version(&mut p);
    let new = crate::draw::shapes::edit::id_of(&run(&mut p.s, "swimlane.insert", json!({"lane": p.lanes[1]})));
    let looks = [new, p.lanes[1]].map(|id| ["fill", "line", "color", "weight"].map(|key| look(&mut p.s, id)[key].clone()));
    assert_eq!(looks[0], looks[1], "the new lane beside the older one");
    assert_eq!(looks[0][0], BAR);
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    for id in [new, p.lanes[0], p.lanes[1]] {
        assert_eq!(of(&mut p.s, id, "fill"), of(&mut p.s, p.beside[2], "fill"), "lane {id}");
    }
}

/// The cards of one page take the theme, and those of the same masters on another page, which has a theme of its own, keep their look until a theme is chosen there.
#[test]
fn a_theme_on_one_page_leaves_the_older_cards_of_a_page_with_another_theme() {
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    let second = run(&mut p.s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    // The masters are of an earlier version again, on two pages with a theme.
    from_an_earlier_version(&mut p);
    run(&mut p.s, "theme.apply", json!({"theme": "plumline", "page": second}));
    let lines = |s: &mut Session, page: u64| -> Vec<serde_json::Value> {
        let shown = run(s, "shape.formatting", json!({"ids": p.cards, "page": page}));
        shown["shapes"].as_array().unwrap().iter().map(|look| look["line"].clone()).collect()
    };
    assert_eq!(lines(&mut p.s, 1)[1], "#6d9ecc", "the first page's manager keeps its own ink");
    let there = run(&mut p.s, "shape.formatting", json!({"ids": [p.beside[2]], "page": second}))["shapes"][0]["line"].clone();
    assert_eq!(lines(&mut p.s, second)[1], there, "the second page's has the theme's");
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let here = of(&mut p.s, p.beside[2], "line");
    assert_eq!(lines(&mut p.s, 1)[1], here, "and the first page's, once a theme is chosen there");
    assert_eq!(lines(&mut p.s, second)[1], there);
    check_session(&p.s).unwrap();
}

/// A container on a locked layer keeps its colours, and an older card there keeps them too while another of its master takes the theme.
#[test]
fn a_structure_on_a_locked_layer_keeps_its_colours() {
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    let other = crate::draw::shapes::edit::drop_shape(&mut p.s, "orgchart.manager", 14.0, 2.0);
    from_an_earlier_version(&mut p);
    run(&mut p.s, "layer.add", json!({"name": "Frozen"}));
    run(&mut p.s, "layer.assign", json!({"ids": [p.cards[1], p.container], "layers": ["Frozen"]}));
    run(&mut p.s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!([of(&mut p.s, p.cards[1], "line"), of(&mut p.s, p.container, "line")], ["#6d9ecc", INK]);
    assert_eq!(of(&mut p.s, other, "line"), of(&mut p.s, p.beside[2], "line"), "one of the same master beside it");
    assert_eq!(of(&mut p.s, p.tinted, "line"), of(&mut p.s, p.beside[2], "line"));
}

/// The parts that this module writes back are DiaCraft's own look, as a page with no theme shows it.
#[test]
fn an_older_drawing_shows_the_colours_of_a_page_with_no_theme() {
    let mut p = Page::new();
    from_an_earlier_version(&mut p);
    assert_plain(&mut p, "an earlier version");
    let numbered = doc(&p.s).page(1).unwrap().shapes.iter().filter(|shape| shape.sheet.cell("QuickStyleFillColor").is_some()).count();
    assert_eq!(numbered, 4, "the callout and the three rectangles alone hold numbers");
}
