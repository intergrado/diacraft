//! **The SI symbol of Title Blocks** (5, M13 and M18): the letters SI in the middle of its circle, light on the black disc of the solid form and dark in the outlined one, which
//! holds the word METRIC under the circle.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_render::{View, page_paper_size};
use serde_json::{Value, json};

/// Pixels to the inch of the pictures that are measured.
const PPI: f64 = 400.0;

/// The radius of the circle, as a share of the width of the box.
const RADIUS: f64 = 0.48;

struct Si {
    session: Session,
    page: u32,
    id: u32,
}

/// Dark pixels as (inches from the page's left, inches from its bottom).
type Dots = Vec<(f64, f64)>;

impl Si {
    fn dropped() -> Si {
        let mut session = Session::isolated();
        session.execute("file.new", &json!({"units": "metric"})).unwrap();
        let page = session.document().unwrap().first_foreground_page().unwrap().id;
        let params = json!({"stencil": "title-blocks", "master": "title-blocks.si-symbol", "page": page, "x": 4.0, "y": 4.0, "snap": false});
        let id = u32::try_from(session.execute("shape.drop", &params).unwrap()["id"].as_u64().unwrap()).unwrap();
        Si { session, page, id }
    }

    fn run(&mut self, command: &str, params: &Value) -> Value {
        self.session.execute(command, params).unwrap_or_else(|why| panic!("{command} {params}: {why}"))
    }

    fn doc(&self) -> &Document {
        self.session.document().unwrap()
    }

    /// The middle of the circle and its radius, in inches on the page.
    fn circle(&self) -> (f64, f64, f64) {
        let doc = self.doc();
        let at = doc.find_shape(Owner::Page(self.page), self.id).unwrap();
        let res = diacraft_doc::Resolver::new(doc);
        let number = |name: &str| {
            let cell = diacraft_doc::CellAddr::direct(name);
            let found = res.resolve(&diacraft_doc::SheetRef::Shape(at.clone()), &cell).unwrap();
            found.value.cell.and_then(|c| c.value.clone()).and_then(|v| v.number()).unwrap()
        };
        (number("PinX"), number("PinY"), RADIUS * number("Width"))
    }

    /// The pixels of the page drawn on white, those of one tone: the dark ones or the light ones. A pixel at the page's edge that the paper covers in part is neither.
    fn pixels(&self, dark: bool) -> Dots {
        let doc = self.doc();
        let (_, height) = page_paper_size(doc, self.page).unwrap();
        let mut renderer = crate::support::untimed::renderer();
        let picture = renderer.render(doc, self.page, &View::fit_page(doc, self.page, PPI).unwrap());
        let width = usize::try_from(picture.width).unwrap();
        picture
            .rgba_premul
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, p)| p[3] == 255 && (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 384) == dark)
            .map(|(at, _)| ((at % width) as f64 / PPI, height - (at / width) as f64 / PPI))
            .collect()
    }

    /// The words the shape shows.
    fn words(&self) -> String {
        let view = shown_text_view(self.doc(), self.page, self.id).unwrap();
        let mut out: String = view.fields.iter().map(|field| field.text.clone()).collect();
        out.push_str(&view.chars);
        out.chars().filter(|c| c.is_alphanumeric()).collect()
    }
}

/// The letters inside the circle stand in its middle and are large: the box round the pixels within 0.7 of the radius whose tone is not the disc's. `solid`: the disc is dark and the letters
/// are light, else the disc is light and the letters are dark.
fn letters(si: &Si, solid: bool) {
    let form = if solid { "solid" } else { "hollow" };
    let (x, y, r) = si.circle();
    let within = |dots: Dots| -> Dots { dots.into_iter().filter(|(px, py)| (px - x).hypot(py - y) < 0.7 * r).collect() };
    let (disc, inside) = (within(si.pixels(solid)), within(si.pixels(!solid)));
    assert!(inside.len() > 50, "{form}: the circle holds letters, {} pixels of the other tone", inside.len());
    assert!(disc.len() > 3 * inside.len(), "{form}: the disc is {} and the letters {}", disc.len(), inside.len());
    let span = |pick: fn(&(f64, f64)) -> f64| {
        let values: Vec<f64> = inside.iter().map(pick).collect();
        (values.iter().copied().fold(f64::MAX, f64::min), values.iter().copied().fold(f64::MIN, f64::max))
    };
    let ((left, right), (bottom, top)) = (span(|p| p.0), span(|p| p.1));
    assert!(
        ((left + right) / 2.0 - x).abs() < 0.06 * r && ((bottom + top) / 2.0 - y).abs() < 0.06 * r,
        "{form}: in the middle, {left} {right} {bottom} {top}"
    );
    assert!(right - left > 0.6 * r && top - bottom > 0.6 * r, "{form}: large enough to read, {} by {}", right - left, top - bottom);
}

/// The box (left, right, bottom, top) of the dark pixels below the circle, if there are any.
fn words_below(si: &Si) -> Option<(f64, f64, f64, f64)> {
    let (x, y, r) = si.circle();
    let mut found = None;
    for (px, py) in si.pixels(true).into_iter().filter(|(px, py)| *py < y - r - 0.02 && (px - x).abs() < r * 2.0) {
        let (left, right, bottom, top) = found.unwrap_or((px, px, py, py));
        found = Some((px.min(left), px.max(right), py.min(bottom), py.max(top)));
    }
    found
}

#[test]
fn the_solid_form_shows_the_letters_and_no_word() {
    let si = Si::dropped();
    letters(&si, true);
    assert_eq!(si.words(), "");
    assert_eq!(words_below(&si), None, "nothing under the circle");
}

#[test]
fn the_hollow_form_shows_the_letters_and_the_word_metric_under_the_circle() {
    let mut si = Si::dropped();
    let params = json!({"id": si.id, "page": si.page, "row": "HollowMetricSISymbol"});
    si.run("shape.run_action", &params);
    letters(&si, false);
    assert_eq!(si.words(), "METRIC");
    let (left, right, bottom, top) = words_below(&si).expect("the word stands under the circle");
    assert!(right - left > 3.0 * (top - bottom), "the word stands on one line: {left} {right} {bottom} {top}");
    si.run("edit.undo", &json!({}));
    assert_eq!(si.words(), "", "one undo step takes the word away");
}
