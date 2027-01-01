//! The colours of a themed structure in a file: each format that keeps the theme of a shape keeps that of a heading and an edge, and the next theme reaches them in the drawing opened again.

use diacraft_doc::{CellAddr, CellName, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{Page, RED, assert_themed, at, cell_number, doc, of, rule};
use crate::run;
use crate::support::native_common::{Dir, same_but_for_the_save_time};

/// The parts of `p` that a theme colours, and the bodies beside them.
fn parts(p: &Page) -> Vec<u32> {
    let mut ids: Vec<u32> = [p.container, p.tinted, p.callout, p.frame, p.pool[0], p.pool[2], p.group].into();
    ids.extend(p.lanes.iter().chain(&p.phases).chain(&p.lists).chain(&p.cards));
    ids.extend(p.cards.map(|card| rule(&p.s, card)));
    ids
}

/// What the controls show of the shapes `ids`: the line, the fill and the colour of the words.
fn looks(s: &mut Session, ids: &[u32]) -> Vec<[Json; 3]> {
    ids.iter().map(|id| ["line", "fill", "color"].map(|key| of(s, *id, key))).collect()
}

fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> (Session, Vec<u8>) {
    run(s, "file.save_as", json!({"path": dir.path(name)}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path(name)}));
    (back, dir.read(name))
}

/// Whether the heading bar of the shape takes no fill and its body, the second figure of four corners and more, takes a solid fill.
fn is_filled_whole(s: &Session, id: u32) -> bool {
    let (d, sheet) = (doc(s), SheetRef::Shape(at(doc(s), id)));
    let res = Resolver::new(d);
    let mut boxes = res.effective_sections(&sheet, "Geometry").unwrap().into_iter().filter(|key| res.effective_rows(&sheet, key).unwrap().len() >= 5);
    let no_fill = |key: &diacraft_doc::SectionKey| {
        let addr = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new("NoFill") };
        res.resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.as_ref()?.number())
    };
    let heading = boxes.next().is_some_and(|key| no_fill(&key).is_some_and(|flag| flag != 0.0));
    let body = boxes.next().is_some_and(|key| no_fill(&key) == Some(0.0));
    cell_number(s, id, "FillPattern") == Some(1.0) && heading && body
}

/// Saved and opened the parts look as they did, and the next theme and none colour them as in the drawing that was not saved.
#[test]
fn a_themed_structure_keeps_the_theme_in_each_file_that_keeps_themes() {
    for name in ["structures.vsdx", "structures.odg", "structures.diacraft"] {
        let mut p = Page::new();
        run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
        assert_themed(&mut p, name);
        let ids = parts(&p);
        let was = looks(&mut p.s, &ids);
        let dir = Dir::new();
        let (mut back, _) = saved_and_opened(&mut p.s, &dir, name);
        assert_eq!(looks(&mut back, &ids), was, "{name}: opened again");
        for theme in ["cinderglow", "none", "plumline"] {
            for s in [&mut p.s, &mut back] {
                run(s, "theme.apply", json!({"theme": theme}));
            }
            assert_eq!(looks(&mut back, &ids), looks(&mut p.s, &ids), "{name}: {theme}");
        }
    }
}

/// A lane of a pool that a person coloured is filled whole in each file that keeps themes, saved new and into the file it was opened from.
#[test]
fn a_coloured_lane_of_a_pool_is_filled_whole_after_a_save() {
    for name in ["lane.vsdx", "lane.odg", "lane.diacraft"] {
        let mut p = Page::new();
        let lane = p.pool[2];
        let dir = Dir::new();
        let (mut back, _) = saved_and_opened(&mut p.s, &dir, name);
        assert!(!is_filled_whole(&back, lane), "{name}: open");
        run(&mut back, "shape.format", json!({"ids": [lane], "fill": RED}));
        assert!(is_filled_whole(&back, lane), "{name}: coloured");
        run(&mut back, "file.save", json!({}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        assert!(is_filled_whole(&again, lane), "{name}: opened again");
        assert_eq!(of(&mut again, lane, "fill"), RED, "{name}");
    }
}

/// Opened and saved again with no edit, a file with themed structures is what it was.
#[test]
fn a_file_with_themed_structures_opened_and_saved_again_is_the_same() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let dir = Dir::new();
    let (mut back, first) = saved_and_opened(&mut p.s, &dir, "first.vsdx");
    let (_, second) = saved_and_opened(&mut back, &dir, "second.vsdx");
    same_but_for_the_save_time(&first, &second);
}

/// A draw.io file holds colours and no theme: the headings and the edges have the colours that the page shows.
#[test]
fn a_draw_io_file_holds_the_colours_that_the_theme_gives_the_headings() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "cinderglow"}));
    let [bar, edge] = ["fill", "line"].map(|key| of(&mut p.s, p.lanes[0], key).as_str().unwrap().to_uppercase());
    let dir = Dir::new();
    run(&mut p.s, "file.save_as", json!({"path": dir.path("structures.drawio")}));
    let file = String::from_utf8(dir.read("structures.drawio")).unwrap().to_uppercase();
    assert!(file.contains(&bar) && file.contains(&edge), "{bar} and {edge}");
}
