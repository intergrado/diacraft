//! The masters whose picture is wider than their box: the hooks of a coat rack reach past the strip that is its box, and the swing of a gate stands over its leaf. The box is what it was, and the whole
//! picture is drawn, taken by a net and shown in a tile and in an export.

use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::stencil::contact_sheet::{MADE_AT, SheetOptions, draw, ink_in};
use diacraft_render::{Renderer, View, page_paper_size};
use serde_json::{Value, json};

/// The masters, each with its stencil.
const MASTERS: [(&str, &str); 3] = [
    ("office-accessories", "office-accessories.coat-rack"),
    ("office-accessories-classic", "office-accessories-classic.coat-rack"),
    ("garden-accessories-classic", "garden-accessories-classic.chain-link-gate"),
];

/// Pixels to the inch of the pictures that are measured.
const PPI: f64 = 200.0;

/// A master dropped in the middle of a new page.
struct Dropped {
    session: Session,
    page: u32,
    id: u64,
}

/// A box on the paper in inches: left, bottom, right, top.
type Area = (f64, f64, f64, f64);

impl Dropped {
    fn new(stencil: &str, master: &str) -> Dropped {
        let mut session = Session::new();
        session.execute("file.new", &json!({"units": "us"})).unwrap();
        let page = session.document().unwrap().first_foreground_page().unwrap().id;
        let answer = session.execute("shape.drop", &json!({"master": master, "stencil": stencil, "page": page, "x": 4.25, "y": 5.5})).unwrap();
        Dropped { session, page, id: answer["id"].as_u64().unwrap() }
    }

    fn run(&mut self, command: &str, params: &Value) -> Value {
        self.session.execute(command, params).unwrap_or_else(|why| panic!("{command}: {why}"))
    }

    /// The box of the shape.
    fn frame(&self) -> Area {
        let doc = self.session.document().unwrap();
        let per_inch = units_per_inch(doc, self.page);
        let corners = shape_corners(doc, self.page, u32::try_from(self.id).unwrap()).unwrap();
        (corners[0].0 / per_inch, corners[0].1 / per_inch, corners[2].0 / per_inch, corners[2].1 / per_inch)
    }

    /// The box of what the page draws, and whether some of it reaches the page's edge.
    fn ink(&self) -> (Area, bool) {
        let doc = self.session.document().unwrap();
        let (_, height) = page_paper_size(doc, self.page).unwrap();
        let mut renderer = Renderer::new();
        renderer.set_paper(None);
        let picture = renderer.render(doc, self.page, &View::fit_page(doc, self.page, PPI).unwrap());
        let ink = ink_in(&picture.rgba_premul, picture.width, PPI, (0.0, height)).expect("the page draws something");
        (ink.paper, ink.at_edge)
    }

    /// Whether a net round `area`, a twentieth of an inch from it, takes the shape.
    fn net_takes(&mut self, (left, bottom, right, top): Area, partial: bool) -> bool {
        let gap = 0.05;
        let corners = [(left - gap, bottom - gap), (right + gap, bottom - gap), (right + gap, top + gap), (left - gap, top + gap)];
        let polygon: Vec<Value> = corners.iter().map(|(x, y)| json!([x, y])).collect();
        let answer = self.run("select.by_region", &json!({"page": self.page, "polygon": polygon, "partial": partial}));
        answer["ids"].as_array().unwrap().iter().any(|id| id.as_u64() == Some(self.id))
    }
}

fn size((left, bottom, right, top): Area) -> (f64, f64) {
    (right - left, top - bottom)
}

#[test]
fn the_whole_picture_is_drawn_past_the_narrow_box() {
    for (stencil, master) in MASTERS {
        let dropped = Dropped::new(stencil, master);
        let ((width, height), (across, up)) = (size(dropped.frame()), size(dropped.ink().0));
        let (long, short) = (width.max(height), width.min(height));
        assert!(short < long / 9.0, "{master}: the box is the strip it was, {width} by {height}");
        assert!(
            (across - long).abs() < 0.12 * long && (up - long).abs() < 0.12 * long,
            "{master}: {across} by {up} is drawn on a box {width} by {height}"
        );
    }
}

#[test]
fn a_net_round_the_whole_picture_takes_the_shape_and_so_does_one_round_its_box() {
    for (stencil, master) in MASTERS {
        let mut dropped = Dropped::new(stencil, master);
        let (frame, (ink, _)) = (dropped.frame(), dropped.ink());
        let whole = (frame.0.min(ink.0), frame.1.min(ink.1), frame.2.max(ink.2), frame.3.max(ink.3));
        assert!(dropped.net_takes(whole, false), "{master}: wholly inside the net");
        assert!(dropped.net_takes(frame, true), "{master}: the box inside the net, a part being enough");
        assert!(dropped.net_takes(frame, false), "{master}: the box inside the net");
    }
}

#[test]
fn a_tile_shows_the_whole_picture() {
    for (stencil, master) in MASTERS {
        let mut session = Session::new();
        session.pin_clock(Some(MADE_AT));
        let options = SheetOptions { paper: None, names: false, tile: 96, ..SheetOptions::default() };
        let sheet = draw(&mut session, stencil, &mut Renderer::new(), &options).unwrap_or_else(|problem| panic!("{stencil}: {}", problem.message));
        let tile = sheet.tiles.iter().find(|tile| tile.master == master).unwrap();
        let inked =
            |x: u32, y: u32| sheet.picture.rgba_premul[((tile.y + y) as usize * sheet.picture.width as usize + (tile.x + x) as usize) * 4 + 3] > 8;
        let places: Vec<(u32, u32)> = (0..tile.height).flat_map(|y| (0..tile.width).map(move |x| (x, y))).filter(|(x, y)| inked(*x, *y)).collect();
        let span = |side: fn(&(u32, u32)) -> u32| (places.iter().map(side).min().unwrap(), places.iter().map(side).max().unwrap());
        let ((left, right), (top, bottom)) = (span(|at| at.0), span(|at| at.1));
        assert!(left > 0 && top > 0 && right < tile.width - 1 && bottom < tile.height - 1, "{master}: cut at the edge of its tile");
        assert!((right - left).abs_diff(bottom - top) < 12, "{master}: {} by {} pixels of a square picture", right - left, bottom - top);
    }
}

#[test]
fn an_export_of_a_page_fitted_to_the_shape_shows_the_whole_picture() {
    for (stencil, master) in MASTERS {
        let mut dropped = Dropped::new(stencil, master);
        let before = size(dropped.ink().0);
        let page = dropped.page;
        dropped.run("page.fit_to_drawing", &json!({"page": page}));
        let (ink, at_edge) = dropped.ink();
        let after = size(ink);
        assert!(!at_edge, "{master}: cut at the page's edge");
        assert!((after.0 - before.0).abs() < 0.02 && (after.1 - before.1).abs() < 0.02, "{master}: {before:?} before, {after:?} on the fitted page");
    }
}
