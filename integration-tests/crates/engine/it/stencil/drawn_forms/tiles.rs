//! The flexible duct patterns, whose box keeps its size of almost nothing while the tile of the drawing reaches past it: a net takes the shape, and a stencil tile and an export
//! show the whole drawing.

use diacraft_engine::Session;
use diacraft_engine::stencil::contact_sheet::{MADE_AT, SheetOptions, draw, ink_in};
use diacraft_render::{Renderer, View, page_paper_size};
use serde_json::{Value, json};

use super::reading::drop_master;
use crate::run;

const PATTERNS: [&str; 2] = ["hvac-ductwork.flexible-duct-pattern", "hvac-ductwork.flexible-duct-pattern-2"];

/// Pixels to the inch of the pictures that are measured.
const PPI: f64 = 200.0;

/// The box of what page 1 draws, in inches (left, bottom, right, top), and whether some of it reaches the page's edge.
fn ink(s: &Session) -> ((f64, f64, f64, f64), bool) {
    let doc = s.document().unwrap();
    let (_, height) = page_paper_size(doc, 1).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let picture = renderer.render(doc, 1, &View::fit_page(doc, 1, PPI).unwrap());
    let ink = ink_in(&picture.rgba_premul, picture.width, PPI, (0.0, height)).expect("the page draws something");
    (ink.paper, ink.at_edge)
}

/// Whether a net over `rect` takes the shape `id`.
fn net_takes(s: &mut Session, id: u32, rect: [f64; 4], partial: bool) -> bool {
    let answer = run(s, "select.by_region", json!({ "page": 1, "rect": rect, "partial": partial }));
    answer["ids"].as_array().unwrap().iter().any(|taken: &Value| taken.as_u64() == Some(u64::from(id)))
}

#[test]
fn a_net_takes_a_duct_tile_round_its_whole_drawing_and_round_its_box_alone_as_a_part() {
    for master in PATTERNS {
        let mut tile = drop_master(master);
        assert!(net_takes(&mut tile.s, tile.id, [3.75, 4.75, 4.25, 5.25], false), "{master}: wholly inside the net");
        assert!(net_takes(&mut tile.s, tile.id, [3.999, 4.999, 4.001, 5.001], true), "{master}: the box alone, as a part");
        assert!(!net_takes(&mut tile.s, tile.id, [3.999, 4.999, 4.001, 5.001], false), "{master}: its drawing reaches out of that net");
    }
}

#[test]
fn an_export_of_a_page_fitted_to_a_duct_tile_shows_the_whole_tile() {
    for master in PATTERNS {
        let mut tile = drop_master(master);
        run(&mut tile.s, "page.fit_to_drawing", json!({ "page": 1 }));
        let ((left, bottom, right, top), at_edge) = ink(&tile.s);
        assert!(!at_edge, "{master}: cut at the page's edge");
        assert!((right - left - 0.4).abs() < 0.05 && (top - bottom - 0.39).abs() < 0.05, "{master}: {} by {}", right - left, top - bottom);
    }
}

#[test]
fn a_stencil_tile_shows_the_whole_duct_tile() {
    let mut s = Session::isolated();
    s.pin_clock(Some(MADE_AT));
    let options = SheetOptions { paper: None, names: false, tile: 96, ..SheetOptions::default() };
    let sheet = draw(&mut s, "hvac-ductwork", &mut Renderer::new(), &options).unwrap_or_else(|problem| panic!("{}", problem.message));
    for master in PATTERNS {
        let tile = sheet.tiles.iter().find(|tile| tile.master == master).unwrap();
        let inked =
            |x: u32, y: u32| sheet.picture.rgba_premul[((tile.y + y) as usize * sheet.picture.width as usize + (tile.x + x) as usize) * 4 + 3] > 8;
        let places: Vec<(u32, u32)> = (0..tile.height).flat_map(|y| (0..tile.width).map(move |x| (x, y))).filter(|(x, y)| inked(*x, *y)).collect();
        assert!(!places.is_empty(), "{master}: an empty tile");
        let span = |side: fn(&(u32, u32)) -> u32| (places.iter().map(side).min().unwrap(), places.iter().map(side).max().unwrap());
        let ((left, right), (top, bottom)) = (span(|at| at.0), span(|at| at.1));
        assert!(left > 0 && top > 0 && right < tile.width - 1 && bottom < tile.height - 1, "{master}: cut at the edge of its tile");
        assert!(right - left > tile.width / 3, "{master}: {} pixels wide, too small to see", right - left);
    }
}
