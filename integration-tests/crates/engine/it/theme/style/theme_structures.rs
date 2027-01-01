//! A theme colours the headings and the edges of a structure and leaves its bodies (`docs/commands/themes.md`): a container, a callout, the frame, the lanes and the phases of a flowchart, a
//! pool, a card of an organization chart and a Cloud Group. Each has the colour that a rectangle of the same Quick Style numbers has.

mod cards;
pub(crate) mod earlier;
mod files;
mod kept;
mod white;
mod whole;
mod words;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, look_of};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";

/// The colours of the parts with no theme.
const INK: &str = "#595959";
const EDGE: &str = "#0c445e";
const BAR: &str = "#115472";
const WHITE: &str = "#ffffff";
const TINT: &str = "#e8eef7";

const THEMES: [&str; 5] = ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"];

/// The page of a flowchart with lanes, a container, a callout, a pool and three cards, with a rectangle of each Quick Style that they have.
pub(super) struct Page {
    pub s: Session,
    pub container: u32,
    pub tinted: u32,
    pub callout: u32,
    pub frame: u32,
    pub lists: [u32; 2],
    pub lanes: Vec<u32>,
    pub phases: Vec<u32>,
    /// The frame, the list and the lane of the pool.
    pub pool: [u32; 3],
    /// An executive, a manager and a position.
    pub cards: [u32; 3],
    /// A Cloud Group.
    pub group: u32,
    /// The rectangles of the numbers 100, 101 and 102.
    pub beside: [u32; 3],
}

/// The shapes of a [`Page`] without its session.
struct Parts {
    container: u32,
    tinted: u32,
    callout: u32,
    frame: u32,
    lists: [u32; 2],
    lanes: Vec<u32>,
    phases: Vec<u32>,
    pool: [u32; 3],
    cards: [u32; 3],
    group: u32,
    beside: [u32; 3],
}

impl Page {
    pub(super) fn new() -> Page {
        let mut s = blank_session();
        Page::on(&mut s, 0.0).with(s)
    }

    /// The shapes, `up` inches higher than those of a first call.
    fn on(s: &mut Session, up: f64) -> Parts {
        let container = id_of(&run(s, "container.add", json!({"style": "frame", "heading": "Plain", "x": 2.0, "y": 9.0 + up})));
        let tinted = id_of(&run(s, "container.add", json!({"style": "tint-strip", "heading": "Tint", "x": 5.5, "y": 9.0 + up})));
        let callout = id_of(&run(s, "callout.insert", json!({"style": "text_line", "x": 8.0, "y": 9.0 + up})));
        let flow = run(s, "swimlane.create", json!({"lanes": 2, "phases": 2, "x": 1.0, "y": 7.0 + up, "length": 6.0}));
        let ids = |of: &str| -> Vec<u32> { flow[of].as_array().unwrap().iter().map(number).collect() };
        let before = all_ids(s);
        drop_shape(s, "bpmn.pool", 12.0, 5.0 + up);
        let pool: Vec<u32> = all_ids(s).into_iter().filter(|id| !before.contains(id)).collect();
        let cards = [("orgchart.executive", 9.0), ("orgchart.manager", 11.5), ("orgchart.position", 14.0)]
            .map(|(master, x)| drop_shape(s, master, x, 7.5 + up));
        let group = drop_shape(s, "cloud-groups.region", 18.0, 5.0 + up);
        let beside = [(100, 10.0), (101, 12.0), (102, 14.0)].map(|(style, x)| styled(s, style, (x, 9.5 + up)));
        Parts {
            container,
            tinted,
            callout,
            frame: number(&flow["frame"]),
            lists: [number(&flow["lane_list"]), number(&flow["phase_list"])],
            lanes: ids("lanes"),
            phases: ids("phases"),
            pool: pool.try_into().unwrap(),
            cards,
            group,
            beside,
        }
    }
}

impl Parts {
    fn with(self, s: Session) -> Page {
        let Parts { container, tinted, callout, frame, lists, lanes, phases, pool, cards, group, beside } = self;
        Page { s, container, tinted, callout, frame, lists, lanes, phases, pool, cards, group, beside }
    }
}

fn number(id: &Json) -> u32 {
    u32::try_from(id.as_u64().unwrap()).unwrap()
}

fn all_ids(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// A rectangle with the number `style` for each colour and matrix of its Quick Style.
fn styled(s: &mut Session, style: u32, (x, y): (f64, f64)) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    for cell in ["LineColor", "FillColor", "FontColor", "LineMatrix", "FillMatrix", "EffectsMatrix", "FontMatrix"] {
        run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("QuickStyle{cell}"), "formula": style.to_string()}));
    }
    id
}

pub(super) fn at(d: &Document, id: u32) -> ShapeRef {
    let page = d.first_foreground_page().unwrap().id;
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on the page"))
}

pub(super) fn shape(s: &Session, id: u32) -> &Shape {
    doc(s).shape(&at(doc(s), id)).unwrap()
}

/// What the controls show of a shape, which is what a picture draws.
pub(super) fn look(s: &mut Session, id: u32) -> Json {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

pub(super) fn of(s: &mut Session, id: u32, key: &str) -> Json {
    look(s, id)[key].clone()
}

/// The number that a cell of a shape comes to.
fn cell_number(s: &Session, id: u32, name: &str) -> Option<f64> {
    let found = Resolver::new(doc(s)).resolve(&SheetRef::Shape(at(doc(s), id)), &CellAddr::direct(name))?;
    found.value.cell?.value.as_ref()?.number()
}

/// The first member of a card, its rule.
fn rule(s: &Session, card: u32) -> u32 {
    shape(s, card).children.iter().find(|member| !member.del).unwrap().id
}

/// Every heading and edge has the colour of the rectangle of its numbers, and every body is as it was.
pub(super) fn assert_themed(p: &mut Page, what: &str) {
    let [first, second, third] = p.beside;
    let s = &mut p.s;
    let paint = |s: &mut Session, id: u32| ["fill", "gradient"].map(|key| of(s, id, key));
    let line = |s: &mut Session, id: u32| of(s, id, "line");
    let (edge, bar) = (line(s, third), paint(s, third));
    for id in [p.container, p.tinted] {
        assert_eq!(line(s, id), edge, "{what}: the edge of container {id}");
    }
    assert_eq!(of(s, p.container, "fill"), "none", "{what}: the body of the plain container");
    assert_eq!(paint(s, p.tinted), [json!(TINT), Json::Null], "{what}: the body of the tinted container");
    for id in std::iter::once(p.frame).chain(p.lanes.clone()).chain(p.phases.clone()) {
        assert_eq!(line(s, id), edge, "{what}: the edge of part {id} of the flowchart");
        assert_eq!(paint(s, id), bar, "{what}: the heading of part {id} of the flowchart");
        assert!(paints_its_heading_alone(s, id), "{what}: part {id} paints its heading and not its body");
    }
    for id in p.lists {
        assert_eq!(of(s, id, "fill"), "none", "{what}: the inside of the flowchart");
    }
    for id in [p.pool[0], p.pool[2]] {
        assert_eq!((line(s, id), paint(s, id)), (line(s, first), paint(s, first)), "{what}: part {id} of the pool");
        assert!(paints_its_heading_alone(s, id), "{what}: part {id} of the pool");
    }
    for (card, beside) in p.cards.into_iter().zip([second, third, first]) {
        assert_eq!(line(s, card), line(s, beside), "{what}: the edge of card {card}");
        assert_eq!(of(s, card, "fill"), WHITE, "{what}: the body of card {card}");
        let rule = rule(s, card);
        assert_eq!(of(s, rule, "fill"), line(s, beside), "{what}: the rule of card {card}");
    }
    let group = p.group;
    assert_eq!((line(s, group), of(s, group, "fill")), (line(s, first), of(s, first, "fill")), "{what}: the edge and the band of a Cloud Group");
    check_session(s).unwrap();
}

/// Whether the first figure of the shape, its heading, takes its fill and its outline none: what it holds shows through.
fn paints_its_heading_alone(s: &Session, id: u32) -> bool {
    let figures: Vec<(bool, usize)> = shape(s, id)
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Geometry")
        .map(|section| {
            let no_fill = section.cells.get("NoFill").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
            (no_fill == Some(0.0), section.rows.len())
        })
        .collect();
    let heading = figures.first().is_some_and(|(filled, _)| *filled);
    // (The corner of a flowchart's frame, beside its title, is filled too.)
    heading && figures.iter().skip(1).any(|(filled, _)| !filled) && figures.iter().filter(|(filled, _)| *filled).count() <= 2
}

/// How many figures of a shape take its line.
fn stroked(s: &Session, id: u32) -> usize {
    let has_line = |section: &diacraft_doc::Section| {
        section.name.as_str() == "Geometry" && section.cells.get("NoLine").and_then(|cell| cell.value.as_ref()?.number()) == Some(0.0)
    };
    shape(s, id).sheet.sections.iter().filter(|section| has_line(section)).count()
}

/// The colours with no theme, as the parts are drawn on a page with none.
pub(super) fn assert_plain(p: &mut Page, what: &str) {
    let s = &mut p.s;
    for id in [p.container, p.tinted, p.phases[0], p.phases[1], p.pool[0], p.pool[2]] {
        assert_eq!(of(s, id, "line"), INK, "{what}: the edge of {id}");
    }
    for id in [p.container, p.phases[0], p.phases[1], p.pool[0], p.pool[2]] {
        assert_eq!(of(s, id, "fill"), "none", "{what}: {id} is open");
    }
    assert_eq!(of(s, p.tinted, "fill"), TINT, "{what}: the tint");
    for (id, lines) in [(p.phases[0], 2), (p.pool[0], 2), (p.pool[2], 1)] {
        assert_eq!(stroked(s, id), lines, "{what}: {id} has no line round its heading");
    }
    for id in std::iter::once(p.frame).chain(p.lanes.clone()) {
        assert_eq!([of(s, id, "line"), of(s, id, "fill")], [json!(EDGE), json!(BAR)], "{what}: part {id} of the flowchart");
    }
    assert_eq!(of(s, p.lanes[0], "color"), WHITE, "{what}: the words of a lane");
    assert_eq!([of(s, p.group, "line"), of(s, p.group, "fill")], [json!("#496179"), json!("#dee3e7")], "{what}: a Cloud Group");
    assert_eq!([of(s, p.cards[1], "line"), of(s, p.cards[1], "fill")], [json!("#6d9ecc"), json!(WHITE)], "{what}: a manager");
}

// ---- a theme on the page ---------------------------------------------------------------------------------------------------------

/// Three themes one after another colour the headings and the edges in one step each, and undo gives the page back. Catches a part that keeps DiaCraft's own colour, a body that is filled, and one that keeps
/// the colour of the theme before.
#[test]
fn each_theme_colours_the_headings_and_the_edges_in_one_step() {
    let mut p = Page::new();
    assert_plain(&mut p, "no theme");
    let before = snapshot(&p.s);
    let mut bars = Vec::new();
    for (step, theme) in ["tidepool", "cinderglow", "fernwood"].into_iter().enumerate() {
        run(&mut p.s, "theme.apply", json!({"theme": theme}));
        assert_eq!(snapshot(&p.s).undo_steps, before.undo_steps + step + 1, "{theme}: one step");
        assert_themed(&mut p, theme);
        bars.push(of(&mut p.s, p.lanes[0], "fill"));
    }
    assert!(bars[0] != bars[1] && bars[1] != bars[2] && !bars.contains(&json!(BAR)), "{bars:?}");
    for _ in 0..3 {
        run(&mut p.s, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&p.s).document, before.document, "undo gives the page back");
}

/// A manager's rule is another colour than a position's, and the heading of a lane another than that of a pool: the numbers decide.
#[test]
fn the_quick_style_numbers_decide_which_colour_of_the_theme_a_part_has() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    let rules = p.cards.map(|card| rule(&p.s, card)).map(|rule| of(&mut p.s, rule, "fill"));
    assert!(rules[0] != rules[1] && rules[1] != rules[2] && rules[0] != rules[2], "{rules:?}");
    assert_ne!(of(&mut p.s, p.lanes[0], "fill"), of(&mut p.s, p.pool[2], "fill"));
    let numbers = |s: &Session, id: u32| ["QuickStyleFillColor", "QuickStyleFillMatrix"].map(|name| cell_number(s, id, name).unwrap());
    for id in [p.container, p.tinted, p.frame, p.lanes[1], p.phases[1], p.cards[1]] {
        assert_eq!(numbers(&p.s, id), [102.0, 102.0], "shape {id}");
    }
    for id in [p.pool[0], p.pool[2], p.cards[2], p.group] {
        assert_eq!(numbers(&p.s, id), [100.0, 100.0], "shape {id}");
    }
    assert_eq!(numbers(&p.s, p.callout), [102.0, 1.0], "the callout");
    assert_eq!(numbers(&p.s, p.cards[0]), [101.0, 101.0], "the executive");
}

/// A variant of gradients gives the headings the gradient of a rectangle and no body any, and a colour set reaches them too.
#[test]
fn a_variant_and_a_colour_set_reach_the_headings_and_no_body_takes_a_gradient() {
    let mut p = Page::new();
    run(&mut p.s, "swimlane.style", json!({"id": p.frame, "style": "fill-1"}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let mut gradients = 0;
    for variant in [1, 2, 3, 0] {
        run(&mut p.s, "theme.variant", json!({"colors": variant, "styles": variant}));
        let [bar, beside] = [p.lanes[0], p.beside[2]].map(|id| ["line", "fill", "gradient"].map(|key| of(&mut p.s, id, key)));
        assert_eq!(bar, beside, "variant {variant}");
        gradients += usize::from(!bar[2].is_null());
        for (body, own) in [(p.tinted, TINT), (p.lists[0], "#7098aa"), (p.lists[1], "#7098aa")] {
            assert_eq!(["fill", "gradient"].map(|key| of(&mut p.s, body, key)), [json!(own), Json::Null], "variant {variant}: the body {body}");
        }
    }
    assert!(gradients > 0, "a variant of gradients is among them");
    let before = of(&mut p.s, p.lanes[0], "fill");
    run(&mut p.s, "theme.color_set", json!({"set": "copper_flake"}));
    assert_ne!(of(&mut p.s, p.lanes[0], "fill"), before);
    assert_eq!(of(&mut p.s, p.lanes[0], "fill"), of(&mut p.s, p.beside[2], "fill"));
}

/// "No theme" gives each part the colour it was made with, and Remove Theme does it for one, until the next theme.
#[test]
fn with_the_theme_off_each_part_has_its_own_colours_again() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "inkstone"}));
    run(&mut p.s, "theme.apply", json!({"theme": "none"}));
    assert_plain(&mut p, "none again");
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let ids: Vec<u32> = [p.container, p.frame, p.lanes[0], p.pool[0], p.cards[1]].into();
    run(&mut p.s, "shape.remove_theme", json!({"ids": ids, "page": 1}));
    let lines = ids.iter().map(|id| of(&mut p.s, *id, "line")).collect::<Vec<_>>();
    assert_eq!(lines, [INK, EDGE, EDGE, INK, "#6d9ecc"], "Remove Theme");
    assert_eq!([of(&mut p.s, p.lanes[0], "fill"), of(&mut p.s, p.pool[0], "fill")], [BAR, "none"]);
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    assert_themed(&mut p, "the next theme");
}

// ---- made on a page with a theme -------------------------------------------------------------------------------------------------

/// Made on a themed page they look as those that were there before the theme, and a lane, a phase and a style put on later as the others.
#[test]
fn a_structure_made_on_a_themed_page_has_the_colours_at_once() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    let parts = Page::on(&mut p.s, 8.0);
    let mut made = parts.with(std::mem::replace(&mut p.s, Session::isolated()));
    assert_themed(&mut made, "made");
    let lane = id_of(&run(&mut made.s, "swimlane.insert", json!({"lane": made.lanes[0]})));
    let phase = run(&mut made.s, "swimlane.insert_phase", json!({"phase": made.phases[1]}));
    let phase = number(&phase["id"]);
    made.lanes.push(lane);
    made.phases.push(phase);
    assert_themed(&mut made, "a lane and a phase added");
    run(&mut made.s, "swimlane.style", json!({"id": made.frame, "style": "side-no-fill-3"}));
    run(&mut made.s, "container.style", json!({"ids": [made.container], "style": "strip"}));
    assert_themed(&mut made, "another style");
}

/// With Apply Theme to New Shapes off a new structure keeps DiaCraft's own colours, and the next theme reaches it.
#[test]
fn a_structure_made_while_new_shapes_take_no_theme_waits_for_the_next_one() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    run(&mut p.s, "theme.apply_to_new_shapes", json!({"on": false}));
    let parts = Page::on(&mut p.s, 8.0);
    let mut made = parts.with(std::mem::replace(&mut p.s, Session::isolated()));
    assert_plain(&mut made, "no theme on new shapes");
    run(&mut made.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_themed(&mut made, "the next theme");
}

// ---- the words -------------------------------------------------------------------------------------------------------------------

/// On every theme and pair of variants the words of a heading read on it at 4.5 to 1, and so do those of a container and a card.
#[test]
fn on_every_theme_and_pair_of_variants_the_words_of_a_heading_read_on_it() {
    use crate::theme::colours::theme_text_on_fill::{contrast, worst_contrast};
    let mut p = Page::new();
    for id in [p.frame, p.phases[0], p.pool[0]] {
        run(&mut p.s, "shape.set_text", json!({"id": id, "text": "Words"}));
    }
    let ids: Vec<u32> = [p.container, p.tinted, p.callout, p.frame, p.lanes[0], p.phases[0], p.pool[0], p.pool[2], p.group].into();
    let mut dark = 0;
    for theme in THEMES {
        run(&mut p.s, "theme.apply", json!({"theme": theme}));
        for (colors, styles) in (0..4).flat_map(|colors| (0..4).map(move |styles| (colors, styles))) {
            run(&mut p.s, "theme.variant", json!({"colors": colors, "styles": styles}));
            for look in look_of(doc(&p.s), 1, &ids).unwrap() {
                // (The callout is open, so its words stand on the paper whatever its fill cells say.)
                let ground = worst_contrast(&look).filter(|_| look.id != p.callout);
                let ratio = ground.unwrap_or_else(|| contrast(look.color, Rgb(255, 255, 255)));
                assert!(ratio >= 4.5, "{theme}, colours {colors}, styles {styles}, shape {}: {ratio}", look.id);
            }
            dark += usize::from(of(&mut p.s, p.lanes[0], "color") != WHITE);
        }
    }
    assert!(dark > 0, "the words of a lane are dark on some theme");
}
