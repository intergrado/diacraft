//! The words on a themed shape are drawn apart from the shape's own fill.
//!
//! The Basic Flowchart's Start/End and Decision hold the Quick Style cells their spec records (M13): 102 in every colour and every matrix. Matrix 102 is the
//! third style of the page's style variant, whose fill is the colour the fill colour cell picks, and the text took the colour the font colour cell picks from a font entry of `phClr`: the same
//! colour as the fill, so the words could not be seen. The theme's own lists (`theme/kit.rs`) are where the text colour comes from, so they are what keeps the words readable.
//!
//! **Readable** is the contrast ratio of WCAG 2 of [`READABLE`] to 1 or more between the text colour and what the words stand on: the fill, or for a gradient its colour at the middle, where a
//! line of words stands. Each end of a gradient must still differ from the words: text drawn in its own fill colour has 1:1. A gradient may run from too light to too dark for any one colour of
//! words, so its edges are not asked for the ratio.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, ShapeLook, StopLook, look_of};
use serde_json::json;

use crate::draw::shapes::edit::id_of;
use crate::run;

macro_rules! start_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn on_every_themed_template_the_words_of_every_master_it_opens_read_on_the_shapes_fill() {
                    super::the_words_of_the_masters_of_a_part_read_on_the_shapes_fill($k);
                }
            }
        )*

        /// The parts there is a test for.
        const TESTED_PARTS: &[usize] = &[$($k),*];
    };
}

start_parts! {
    part_1 => 0,
    part_2 => 1,
    part_3 => 2,
    part_4 => 3,
    part_5 => 4,
    part_6 => 5,
    part_7 => 6,
    part_8 => 7,
    part_9 => 8,
    part_10 => 9,
    part_11 => 10,
    part_12 => 11,
    part_13 => 12,
    part_14 => 13,
    part_15 => 14,
    part_16 => 15,
    part_17 => 16,
    part_18 => 17,
    part_19 => 18,
    part_20 => 19,
}

/// The lowest contrast ratio at which the words count as readable on their fill: what WCAG 2 asks of normal text.
pub(crate) const READABLE: f64 = 4.5;

/// The floor of the stencils in [`OWN_WORDS`], whose words are not the theme's: enough to tell them from their fill, and no more.
const FAINT: f64 = 1.5;

/// A master of the Flowchart stencil for each Quick Style number its masters hold in every colour and matrix (M13): 100, 101, 102 and 103.
pub(crate) const ONE_OF_EACH_STYLE: [(&str, u32); 4] = [("process", 100), ("document", 101), ("decision", 102), ("data", 103)];

/// The five themes of the catalogue.
pub(crate) const THEMES: [&str; 5] = ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"];

/// The stencils whose masters take a colour of words of their own, not the theme's dark, light or black, and the look that gives it: only [`FAINT`] is asked of them. The list only shrinks.
const OWN_WORDS: [&str; 0] = [];

/// The masters whose member gives its words a grey of their own, struck through: a task that is done. They are held to [`FAINT`].
const DONE: [&str; 2] = ["todo-list.task-marked", "todo-list.task-2-marked"];

/// The masters whose words stand on a member in the theme's text colour, over parts of several fills: the colour is the master's, and no rule turns it by what lies under it.
const IN_THE_THEMES_COLOUR: [&str; 2] = ["charting.pie-chart", "charting.vertical-text-3-d-bar"];

/// The masters whose own rule refuses a word: their `LockTextEdit` is on, or that of the member their words go to. The list is what the sweep finds: one that takes a word goes from it.
const LOCKED_WORDS: [&str; 38] = [
    "audit.title-block",
    "brainstorming.multiple-topic",
    "business-frameworks.5-whys-four",
    "charting.feature-on-off",
    "charting.yes-no-box",
    "com-ole.boundary",
    "cycle.circular-arrow",
    "cycle.pie-arc",
    "gantt.gantt-chart-frame",
    "gantt.milestone",
    "gantt.row",
    "gantt.task-bar",
    "house-of-quality.correlations",
    "idef0.activity-box",
    "orgchart.multiple-shapes",
    "orgchart.three-positions",
    "process-steps.numbered-caption",
    "timeline.block-timeline",
    "timeline.cylindrical-timeline",
    "timeline.expanded-timeline",
    "timeline.line-timeline",
    "ui-cursors.background",
    "ui-cursors.busy",
    "ui-cursors.diagonal-resize-1",
    "ui-cursors.diagonal-resize-2",
    "ui-cursors.help",
    "ui-cursors.horizontal-resize",
    "ui-cursors.link-select",
    "ui-cursors.move",
    "ui-cursors.precision",
    "ui-cursors.select",
    "ui-cursors.text",
    "ui-cursors.unavailable",
    "ui-cursors.vertical-resize",
    "ui-toolbars.menu-item-separator",
    "uml-class.separator",
    "uml-database.primary-key-separator",
    "uml-sequence.activation",
];

/// The colour of a page with no background of its own, which words off their shape stand on.
pub(crate) const PAGE: Rgb = Rgb(255, 255, 255);

/// The parts the sweep is cut into, each a test of its own that nextest runs side by side: a part holds every piece ([`pieces`]) whose place in the list leaves its number when divided by this
/// count, so that the parts together hold each master of each start once.
const START_PARTS: usize = 20;

/// The most masters of one stencil that one piece of the sweep drops: a larger stencil is cut into pieces of this many, so that no part holds a large one whole.
const PIECE: usize = 20;

/// The built-in groups whose own figure a theme colours with shades of it on their members: a word stands on the front.
const FIGURE_GROUPS: [&str; 5] =
    ["cube", "decorative.ribbon", "decorative.down-ribbon", "decorative.curved-up-ribbon", "decorative.curved-down-ribbon"];

/// What the sweep found on one start of one template.
#[derive(Default)]
struct Sweep {
    checked: usize,
    refused: Vec<String>,
    /// The groups with words of their own that the picture was asked of.
    groups: usize,
    unreadable: Vec<String>,
}

/// One start of a template whose page selects a theme: the template, the units, the label that names the theme in a failure, and the stencils whose masters this is the first start to drop with
/// that theme.
struct Start {
    template: &'static str,
    units: String,
    label: String,
    fresh: Vec<&'static str>,
}

/// One piece of the sweep: masters of one stencil that a start opens, each as `(stencil, master)`, on a drawing of their own.
struct Piece {
    template: &'static str,
    units: String,
    label: String,
    masters: Vec<(&'static str, &'static str)>,
}

/// The contrast ratio of WCAG 2 between two colours: 1 for the same colour, 21 for black on white.
pub(crate) fn contrast(a: Rgb, b: Rgb) -> f64 {
    diacraft_color::Rgba::rgb(a.0, a.1, a.2).contrast(diacraft_color::Rgba::rgb(b.0, b.1, b.2))
}

/// A channel `share` of the way from `a` to `b`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the channel is rounded and clamped to 0 to 255")]
fn between(a: u8, b: u8, share: f64) -> u8 {
    (f64::from(a) + (f64::from(b) - f64::from(a)) * share).round().clamp(0.0, 255.0) as u8
}

/// The colour and the transparency (percent) of a gradient at its middle, between the stops on either side in sRGB, as a picture draws it.
fn middle(stops: &[StopLook]) -> Option<(Rgb, f64)> {
    let after = stops.iter().position(|s| s.position >= 0.5)?;
    let (to, from) = (stops.get(after)?, stops.get(after.saturating_sub(1))?);
    let span = to.position - from.position;
    let share = if span > 0.0 { (0.5 - from.position) / span } else { 1.0 };
    let (a, b) = (from.colour, to.colour);
    let transparency = from.transparency + (to.transparency - from.transparency) * share;
    Some((Rgb(between(a.0, b.0, share), between(a.1, b.1, share), between(a.2, b.2, share)), transparency))
}

/// What the words of a shape stand on: its gradient's colour at the middle, else its fill, with the paper seen through as much of it as is transparent, or `None` where it paints nothing.
fn ground(look: &ShapeLook) -> Option<Rgb> {
    let (Rgb(r, g, b), transparency) = match &look.fx.gradient {
        Some(gradient) => middle(&gradient.stops)?,
        None => (look.fill?, look.fx.fill_transparency),
    };
    let paper = transparency / 100.0;
    Some(Rgb(between(r, PAGE.0, paper), between(g, PAGE.1, paper), between(b, PAGE.2, paper)))
}

/// The contrast of a shape's text colour with what the words stand on, or `None` where the fill paints nothing.
pub(crate) fn worst_contrast(look: &ShapeLook) -> Option<f64> {
    ground(look).map(|behind| contrast(look.color, behind))
}

/// Whether the words are drawn in exactly a colour the fill paints with: the fill, or a stop of its gradient.
pub(crate) fn in_its_own_fill(look: &ShapeLook) -> bool {
    look.fill == Some(look.color) || look.fx.gradient.iter().any(|g| g.stops.iter().any(|s| s.colour == look.color))
}

#[expect(clippy::cast_possible_truncation, reason = "the test's colour is six hex digits")]
fn rgb(hex: u32) -> Rgb {
    Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// A new drawing from the Basic Flowchart in `units`, with a Start/End, a Decision and a Process dropped and a word typed on each. → their looks, in that order.
fn three_flowchart_shapes(units: &str) -> Vec<ShapeLook> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": units}));
    let ids: Vec<u32> = [("terminator", 7.6, "TermWord"), ("decision", 4.6, "DecWord"), ("process", 2.9, "ProcWord")]
        .into_iter()
        .map(|(master, y, word)| {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": 3.0, "y": y})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": word}));
            id
        })
        .collect();
    look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks of the three shapes")
}

#[test]
fn the_words_on_start_end_and_decision_of_the_basic_flowchart_are_not_drawn_in_their_fill_colour() {
    for units in ["us", "metric"] {
        let looks = three_flowchart_shapes(units);
        let [terminator, decision, process] = [&looks[0], &looks[1], &looks[2]];
        // The fills are the template's design: the plain colour of variant colour 2 for the two of style 102, and the pale tint of colour 0 for Process.
        assert_eq!(terminator.fill, Some(rgb(0xA7C957)), "{units}: Start/End's fill");
        assert_eq!(decision.fill, Some(rgb(0xA7C957)), "{units}: Decision's fill");
        assert_eq!(process.fill, Some(rgb(0xD0DED0)), "{units}: Process's fill");
        // The words of the pale fill and of the plain one are the theme's dark colour, `dk1`.
        assert_eq!(process.color, rgb(0x1E2A20), "{units}: Process's words");
        assert_eq!(terminator.color, rgb(0x1E2A20), "{units}: Start/End's words");
        assert_eq!(decision.color, rgb(0x1E2A20), "{units}: Decision's words");
        for (name, look) in [("Start/End", terminator), ("Decision", decision), ("Process", process)] {
            let worst = worst_contrast(look).expect("a filled shape");
            assert!(
                look.fill != Some(look.color) && worst >= READABLE,
                "{units}: {name}'s words are drawn in {:?} on {:?}, a contrast of {worst:.2}:1 (at least {READABLE}:1 reads)",
                look.color,
                look.fill
            );
        }
    }
}

/// A scheme that is no theme gives the page its own six font entries, and the page keeps its style variant, which picks the third entry for a plain colour: so a scheme
/// must hold the themes' fonts, or picking one would draw the words in their fill's own colour again.
#[test]
fn an_effects_pick_keeps_the_words_on_start_end_and_decision_apart_from_their_fill() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let ids: Vec<u32> = [("terminator", 7.6), ("decision", 4.6)]
        .into_iter()
        .map(|(master, y)| {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": 3.0, "y": y})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
            id
        })
        .collect();
    let listed = run(&mut s, "theme.list", json!({}));
    let schemes: Vec<String> = listed["schemes"]
        .as_array()
        .expect("the schemes")
        .iter()
        .filter(|scheme| scheme["kind"] == "scheme")
        .filter_map(|scheme| scheme["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(schemes.len(), 12, "the schemes that are no themes: {schemes:?}");
    for scheme in &schemes {
        run(&mut s, "theme.effects", json!({"scheme": scheme}));
        for look in look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks") {
            let worst = worst_contrast(&look).expect("a filled shape");
            assert!(!in_its_own_fill(&look) && worst >= READABLE, "{scheme}: {:?} on {:?}, {worst:.2}:1", look.color, look.fill);
            assert_eq!(look.color, rgb(0x1E2A20), "{scheme}: the words stay the theme's dark colour");
        }
    }
}

/// One of each Quick Style's flowchart shapes with a word on it, on a new drawing that is given `theme`.
#[expect(clippy::cast_precision_loss, reason = "the four quick styles are exact in f64")]
pub(crate) fn one_of_each_style(theme: &str) -> (Session, Vec<u32>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "stencil.open", json!({"id": "flowchart"}));
    let ids: Vec<u32> = ONE_OF_EACH_STYLE
        .iter()
        .enumerate()
        .map(|(k, (master, _))| {
            let x = 1.5 + 2.0 * k as f64;
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": x, "y": 4.0})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
            id
        })
        .collect();
    run(&mut s, "theme.apply", json!({"theme": theme}));
    (s, ids)
}

/// The words of each Quick Style on a pair of variants of a theme: the failure for a shape whose words are drawn in a colour of its fill, or stand below [`READABLE`].
fn pair_of_variants(s: &mut Session, ids: &[u32], theme: &str, colours: u32, styles: u32) -> Vec<(&'static str, String)> {
    run(s, "theme.variant", json!({"colors": colours, "styles": styles}));
    let looks = look_of(s.document().expect("a drawing"), 1, ids).expect("the looks");
    ONE_OF_EACH_STYLE
        .iter()
        .zip(&looks)
        .filter_map(|((master, style), look)| {
            let worst = worst_contrast(look).expect("a filled shape");
            (in_its_own_fill(look) || worst < READABLE).then(|| {
                let stops = look.fx.gradient.as_ref().map(|g| g.stops.iter().map(|s| s.colour).collect::<Vec<_>>());
                let said = format!(
                    "{theme}, colours {colours}, styles {styles}: {master} ({style}) has {:?} on {:?} (stops {stops:?}), {worst:.2}:1",
                    look.color, look.fill
                );
                (*master, said)
            })
        })
        .collect()
}

#[test]
fn in_each_of_the_twenty_variants_of_the_gallery_the_words_of_each_quick_style_read_on_what_they_stand_on() {
    let mut unreadable = Vec::new();
    for theme in THEMES {
        let (mut s, ids) = one_of_each_style(theme);
        for variant in 0..4 {
            unreadable.extend(pair_of_variants(&mut s, &ids, theme, variant, variant).into_iter().map(|(_, said)| said));
        }
    }
    let places = THEMES.len() * 4 * ONE_OF_EACH_STYLE.len();
    assert!(
        unreadable.is_empty(),
        "{} of {places} places of the gallery draw words that cannot be read:\n{}",
        unreadable.len(),
        unreadable.join("\n")
    );
}

/// The Colors and the Effects menus and `theme.variant` with one of its two numbers pick the colours and the styles apart, which the lists' own words are not worked out for.
#[test]
fn in_the_pairs_of_variants_the_gallery_does_not_offer_the_words_of_each_quick_style_read_too() {
    let mut unreadable = Vec::new();
    for theme in THEMES {
        let (mut s, ids) = one_of_each_style(theme);
        for colours in 0..4 {
            for styles in (0..4).filter(|styles| *styles != colours) {
                unreadable.extend(pair_of_variants(&mut s, &ids, theme, colours, styles).into_iter().map(|(_, said)| said));
            }
        }
    }
    let places = THEMES.len() * 12 * ONE_OF_EACH_STYLE.len();
    assert!(unreadable.is_empty(), "{} of {places} places draw words that cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}

/// A word on the Cube and on each ribbon reads on the front that the theme colours: in the twenty variants of the gallery as the picture shows it, and in every other pair of variants as the
/// cells say.
#[test]
fn on_every_theme_and_pair_of_variants_a_word_on_a_cube_and_on_a_ribbon_reads_on_its_front() {
    let mut unreadable = Vec::new();
    for theme in THEMES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let ids: Vec<u32> = (0_u8..)
            .zip(FIGURE_GROUPS)
            .map(|(k, master)| {
                let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 1.5 + 2.0 * f64::from(k), "y": 4.0})));
                run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
                id
            })
            .collect();
        run(&mut s, "theme.apply", json!({"theme": theme}));
        let fronts = look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks");
        assert!(fronts.iter().all(|look| look.fill.is_some_and(|fill| fill != rgb(0xFF_FFFF))), "{theme} colours each front");
        for (colours, styles) in (0..4).flat_map(|colours| (0..4).map(move |styles| (colours, styles))) {
            run(&mut s, "theme.variant", json!({"colors": colours, "styles": styles}));
            let d = s.document().expect("a drawing");
            let looks = look_of(d, 1, &ids).expect("the looks");
            for ((master, id), look) in FIGURE_GROUPS.iter().zip(&ids).zip(&looks) {
                let told = worst_contrast(look).expect("a filled front");
                let drawn = if colours == styles { seen_contrast(d, *id, look.color).expect("the word is drawn") } else { told };
                if told < READABLE || drawn < READABLE {
                    let (words, front) = (look.color, look.fill);
                    unreadable.push(format!(
                        "{theme}, colours {colours}, styles {styles}: {master} has {words:?} on {front:?}, {told:.2}:1, drawn {drawn:.2}:1"
                    ));
                }
            }
        }
    }
    assert!(unreadable.is_empty(), "{} words cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}

/// A number a cell of the dropped shape `id` holds, by the cell's name.
fn number(d: &diacraft_doc::Document, id: u32, name: &str) -> Option<f64> {
    let at = d.find_shape(diacraft_doc::Owner::Page(crate::stencil::model::figure_scale::first_page(d)), id)?;
    let res = diacraft_doc::Resolver::new(d);
    let found = res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(name))?;
    let value = found.value.cell?.value.as_ref()?;
    value.number().or_else(|| match value.text().to_ascii_uppercase().as_str() {
        "TRUE" => Some(1.0),
        "FALSE" => Some(0.0),
        _ => None,
    })
}

/// Where the shape's text block lies: `None` where it overlaps the box; off the box, `Some(true)` where the words grow away from the shape whatever lines they take (the block is
/// beside the box, or below it with its words starting at its top, `VerticalAlign` 0, or above it with its words ending at its bottom, 2), and `Some(false)` where they are centred in a
/// block below or above it, which they leave towards the shape when they are taller than it. An edge within a thousandth of an inch of the box is on it: the specs' shares have three
/// figures, which leave a block below a node a few ten-thousandths of an inch over its edge.
pub(crate) fn block_off_the_box(d: &diacraft_doc::Document, id: u32) -> Option<bool> {
    let cell = |name| number(d, id, name).unwrap_or(f64::NAN);
    let (width, height) = (cell("Width"), cell("Height"));
    let left = cell("TxtPinX") - cell("TxtLocPinX");
    let bottom = cell("TxtPinY") - cell("TxtLocPinY");
    let (right, top) = (left + cell("TxtWidth"), bottom + cell("TxtHeight"));
    let align = number(d, id, "VerticalAlign").unwrap_or(1.0);
    let tiny = 1.0e-3;
    if right <= tiny || left >= width - tiny {
        Some(true)
    } else if top <= tiny {
        Some(align < 0.5)
    } else if bottom >= height - tiny {
        Some(align > 1.5)
    } else {
        None
    }
}

/// Whether the words of the shape `id` stay in its text block: as they wrap in its width, they are no taller than it, margins and all (`TEXTHEIGHT`), so that centred words do not
/// reach past its edges.
fn words_in_their_block(s: &mut Session, id: u32) -> bool {
    let answer = run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": "IF(TEXTHEIGHT(TheText,TxtWidth)<=TxtHeight+0.001,1,0)"}));
    answer["value"].as_f64().is_some_and(|v| v > 0.5)
}

/// Whether the shape is no group and each of its `Geometry` sections keeps its fill from being painted (`NoFill`, or `NoShow`), so that its words stand on the paper.
pub(crate) fn paints_no_fill(d: &diacraft_doc::Document, id: u32) -> bool {
    let Some(at) = d.find_shape(diacraft_doc::Owner::Page(crate::stencil::model::figure_scale::first_page(d)), id) else { return false };
    let res = diacraft_doc::Resolver::new(d);
    if d.shape(&at).is_some_and(|shape| !shape.children.is_empty()) {
        return false;
    }
    let sheet = diacraft_doc::SheetRef::Shape(at);
    let sections = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
    let set = |ix: Option<u32>, cell: &str| {
        let found = res.resolve(&sheet, &diacraft_doc::CellAddr::in_section("Geometry", ix, cell));
        found.and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(|flag| flag != 0.0)
    };
    !sections.is_empty() && sections.iter().all(|section| set(section.ix, "NoFill") || set(section.ix, "NoShow"))
}

/// Whether the shape keeps its words hidden (`HideText`), so that none are drawn.
fn words_hidden(d: &diacraft_doc::Document, id: u32) -> bool {
    number(d, id, "HideText").is_some_and(|n| n.abs() > 0.5)
}

/// A shape of the master at `at` with a word on it. → the shape that holds the word, which on some groups is a member. A master that its own rule refuses gives no words of an error ([`LOCKED_WORDS`]), and any other refusal says why.
fn dropped_with_a_word(s: &mut Session, stencil: &str, master: &str, at: (f64, f64)) -> Result<u32, Option<String>> {
    let made = s
        .execute("shape.drop", &json!({"master": master, "stencil": stencil, "page": 1, "x": at.0, "y": at.1}))
        .map_err(|why| Some(why.to_string()))?;
    let id = made["id"].as_u64().and_then(|id| u32::try_from(id).ok()).ok_or_else(|| Some("no shape".to_owned()))?;
    match (s.execute("shape.set_text", &json!({"id": id, "text": "Word"})), LOCKED_WORDS.contains(&master)) {
        (Ok(_), false) => Ok(diacraft_engine::draw::typing_target(s.document().expect("a drawing"), 1, id)),
        (Ok(_), true) => Err(Some("it takes a word: take it off the list of the locked ones".to_owned())),
        (Err(why), listed) => Err((!listed || !why.to_string().contains("LockTextEdit")).then(|| why.to_string())),
    }
}

/// Whether the shape is a group that shows words of its own, or a member that holds those of its group, whose colour nobody chose: it is the root style's, or the theme's answer to a group that asks for it (a UML classifier, a BPMN task).
fn unchosen_words_on_a_group(d: &diacraft_doc::Document, id: u32) -> bool {
    let Some(at) = d.find_shape(diacraft_doc::Owner::Page(crate::stencil::model::figure_scale::first_page(d)), id) else { return false };
    if at.path.len() == 1 && !d.shape(&at).is_some_and(|shape| !shape.children.is_empty() && shape.text.is_some()) {
        return false;
    }
    let color = diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Color");
    let found = diacraft_doc::Resolver::new(d).resolve(&diacraft_doc::SheetRef::Shape(at), &color);
    found.is_some_and(|found| {
        diacraft_calc::names_no_property(&found)
            || matches!(found.value.source, diacraft_doc::Source::Style { id: 0, .. } | diacraft_doc::Source::Default)
    })
}

/// Where the shape `id` is on the first page: the place of the shape in the page's own list that is it or holds it, and the places of the members on the way from there.
fn way_to(d: &diacraft_doc::Document, id: u32) -> (usize, Vec<usize>) {
    let page = diacraft_doc::Owner::Page(crate::stencil::model::figure_scale::first_page(d));
    let at = d.find_shape(page, id).expect("the shape");
    let mut steps = at.path.iter().map(|step| usize::try_from(*step).expect("a place"));
    (steps.next().expect("a place on the page"), steps.collect())
}

/// The member of `shape` that the places `inner` lead to; `shape` itself for none.
fn member_at<'a>(shape: &'a mut Arc<diacraft_doc::Shape>, inner: &[usize]) -> &'a mut diacraft_doc::Shape {
    let mut held = Arc::make_mut(shape);
    for step in inner {
        held = Arc::make_mut(held.children.get_mut(*step).expect("a member"));
    }
    held
}

/// The document with the shape `id` alone on its first page, within the groups that hold it, with its words or without them.
fn alone(d: &diacraft_doc::Document, id: u32, words: bool) -> diacraft_doc::Document {
    let (place, inner) = way_to(d, id);
    let mut d = d.clone();
    let page = Arc::make_mut(d.pages.get_mut(0).expect("the first page"));
    let mut shape = page.shapes.get(place).expect("the shape").clone();
    if !words {
        member_at(&mut shape, &inner).text = Some(Arc::default());
    }
    page.shapes = [shape].into_iter().collect();
    page.connects = Default::default();
    d
}

/// The page of the shape `id` and a view of the three inches around its pin, or around that of the group that holds it, at 150 pixels to an inch.
fn close_view(d: &diacraft_doc::Document, id: u32) -> Option<(u32, diacraft_render::View)> {
    const DENSITY: f64 = 150.0;
    const REACH: f64 = 3.0;
    let page = crate::stencil::model::figure_scale::first_page(d);
    let (width, height) = diacraft_render::page_paper_size(d, page)?;
    let scale = width / number_of_the_page(d, "PageWidth")?;
    let on_page = d.pages.get(0)?.shapes.get(way_to(d, id).0)?.id;
    let (x, y) = (number(d, on_page, "PinX")? * scale, number(d, on_page, "PinY")? * scale);
    assert!(height > 0.0 && x.is_finite() && y.is_finite());
    let side = 2.0 * REACH * DENSITY;
    let to_px = kurbo::Affine::new([DENSITY, 0.0, 0.0, -DENSITY, (REACH - x) * DENSITY, (REACH + y) * DENSITY]);
    Some((page, diacraft_render::View { to_px, width: side as u32, height: side as u32 }))
}

/// A premultiplied pixel on white paper.
fn on_white(px: &[u8; 4]) -> [u8; 3] {
    [px[0], px[1], px[2]].map(|c| c.saturating_add(255 - px[3]))
}

/// The contrast of the words of a shape with what one sees behind them: the shape is drawn with its words and without them, and each pixel that the words cover is held against the pixel that was
/// there. → The ratio at the middle of the pixels in order, so that at least half of the words reads as well; 0 for words that are drawn in another colour than `words`, and `None` where no word is
/// drawn.
pub(crate) fn seen_contrast(d: &diacraft_doc::Document, id: u32, words: Rgb) -> Option<f64> {
    /// How far a channel of a pixel may be from the words' colour and still be covered by them.
    const COVERED: i32 = 40;
    let (page, view) = close_view(d, id)?;
    let drawn = |words: bool| crate::support::untimed::renderer().render(&alone(d, id, words), page, &view).rgba_premul;
    let near = |px: [u8; 3]| px.iter().zip([words.0, words.1, words.2]).all(|(a, b)| (i32::from(*a) - i32::from(b)).abs() <= COVERED);
    let (with, without) = (drawn(true), drawn(false));
    let covered: Vec<_> = with.as_chunks::<4>().0.iter().zip(without.as_chunks::<4>().0).filter(|(a, b)| a != b).collect();
    if covered.is_empty() {
        return None;
    }
    let mut ratios: Vec<f64> = covered
        .iter()
        .map(|(a, b)| (on_white(a), on_white(b)))
        .filter(|(a, _)| near(*a))
        .map(|(_, [r, g, b])| contrast(words, Rgb(r, g, b)))
        .collect();
    ratios.sort_by(f64::total_cmp);
    Some(ratios.get(ratios.len() / 2).copied().unwrap_or(0.0))
}

/// How much of the words of the group `id` reads at [`READABLE`]: the share of their letters on which `words`, the colour that is answered for them, does, and the larger of the shares on which
/// black and white do. `None` where no word is drawn.
///
/// The letters are the pixels that they cover by half or more, told by drawing them in two colours. [`seen_contrast`] takes the pixels that look like the words, and those are more where the words
/// cannot be told from what lies under them, such as the rim of a black letter on a dark outline.
pub(crate) fn share_that_reads(d: &diacraft_doc::Document, id: u32, words: Rgb) -> Option<(f64, f64)> {
    let (page, view) = close_view(d, id)?;
    let drawn = |d: &diacraft_doc::Document| crate::support::untimed::renderer().render(d, page, &view).rgba_premul;
    let (_, inner) = way_to(d, id);
    let in_colour = |colour: &str| {
        let mut d = alone(d, id, true);
        let page = Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let shape = member_at(page.shapes.get_mut(0).expect("the shape"), &inner);
        let at = diacraft_doc::CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Color");
        let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(colour));
        Arc::make_mut(&mut shape.sheet).set_cell(&at, cell).expect("the colour");
        drawn(&d)
    };
    let (bare, shown, magenta, green) = (drawn(&alone(d, id, false)), drawn(&alone(d, id, true)), in_colour("#FF00FF"), in_colour("#00FF00"));
    let [bare, shown, magenta, green] = [&bare, &shown, &magenta, &green].map(|picture| picture.as_chunks::<4>().0);
    let cover = |n: usize| on_white(&green[n])[1].saturating_sub(on_white(&magenta[n])[1]);
    let under: Vec<Rgb> = (0..bare.len()).filter(|n| cover(*n) >= 128).map(|n| on_white(&bare[n])).map(|[r, g, b]| Rgb(r, g, b)).collect();
    for n in (0..bare.len()).filter(|n| cover(*n) == 255) {
        let [r, g, b] = on_white(&shown[n]);
        assert_eq!(Rgb(r, g, b), words, "shape {id}: a pixel within a letter is not in the colour that is answered");
    }
    let share = |words: Rgb| under.iter().filter(|ground| contrast(words, **ground) >= READABLE).count() as f64 / under.len() as f64;
    (!under.is_empty()).then(|| (share(words), share(Rgb(0, 0, 0)).max(share(PAGE))))
}

/// Whether words of which the share `share` reads are as well as one colour can have them: half of them read, or nearly half where what lies under them is parted so evenly that no colour reads on much
/// more (`best`). Where the letters lie is reckoned without the font, which does not tell 48 parts of a hundred from 52.
pub(crate) fn reads_as_one_colour_can(share: f64, best: f64) -> bool {
    share >= 0.5 || (share >= 0.4 && best < 0.6)
}

/// A number that the first page holds.
fn number_of_the_page(d: &diacraft_doc::Document, name: &str) -> Option<f64> {
    let page = diacraft_doc::SheetRef::Page(crate::stencil::model::figure_scale::first_page(d));
    diacraft_doc::Resolver::new(d).resolve(&page, &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number().filter(|n| *n > 0.0)
}

/// Drops `masters` (each `(stencil, master)`) on a new drawing from `template` in `units`, types a word on each, and checks that the words read on what they stand on: the shape's
/// fill (and every gradient stop), or the page where the words stand off the shape (the text block lies off its box and the words cannot grow back over it). Hidden words are not
/// drawn and are passed over. **Where the cells say that a word does not read, the picture decides** ([`seen_contrast`]): a word may stand on a thick line, or be larger than its shape. A group has
/// its words on its members, and its own fill cells say nothing of them, so the picture alone is asked of one whose words nobody gave a colour, on a page with a theme ([`share_that_reads`]).
#[expect(clippy::cast_precision_loss, reason = "the catalogue holds far fewer than 2^53 masters")]
fn sweep_start(template: &str, units: &str, label: &str, masters: &[(&'static str, &'static str)], floor: f64, found: &mut Sweep) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": template, "units": units}));
    let mut dropped = Vec::new();
    for &(stencil, master) in masters {
        let k = dropped.len();
        let (x, y) = (1.0 + (k % 12) as f64 * 0.8, 1.0 + (k / 12) as f64 * 0.8);
        match dropped_with_a_word(&mut s, stencil, master, (x, y)) {
            Ok(id) => dropped.push((stencil, master, id)),
            Err(None) => {}
            Err(Some(why)) => found.refused.push(format!("{stencil}/{master}: {why}")),
        }
    }
    let ids: Vec<u32> = dropped.iter().map(|d| d.2).collect();
    let d = s.document().expect("a drawing");
    let looks = look_of(d, 1, &ids).expect("the looks");
    let themed = number_of_the_page(d, "ThemeIndex").is_some();
    let placed: Vec<(bool, Option<bool>)> = ids.iter().map(|id| (words_hidden(d, *id), block_off_the_box(d, *id))).collect();
    for (((stencil, master, id), look), (hidden, off)) in dropped.iter().zip(&looks).zip(placed) {
        found.checked += 1;
        if hidden {
            continue;
        }
        if unchosen_words_on_a_group(s.document().expect("a drawing"), *id) {
            let read = || share_that_reads(s.document().expect("a drawing"), *id, look.color);
            let Some((share, best)) = themed.then(read).flatten() else { continue };
            found.groups += 1;
            let said =
                format!("{template} ({units}){label}: the group {stencil}/{master} has {:?}, which reads on {share:.2} of the letters", look.color);
            if !reads_as_one_colour_can(share, best) && !IN_THE_THEMES_COLOUR.contains(master) {
                found.unreadable.push(format!("{said}, and one colour on {best:.2}"));
            } else if share < 0.5 {
                eprintln!("{said}, and one colour on {best:.2}: parted evenly");
            }
            continue;
        }
        // What lies under the words of a member is the figure of its group, which its own cells do not tell: the picture alone is asked.
        let on_a_member = !way_to(s.document().expect("a drawing"), *id).1.is_empty();
        let off = !on_a_member
            && (match off {
                Some(true) => true,
                Some(false) => words_in_their_block(&mut s, *id),
                None => false,
            } || paints_no_fill(s.document().expect("a drawing"), *id));
        let (worst, own) = if on_a_member {
            (Some(0.0), true)
        } else if off {
            (Some(contrast(look.color, PAGE)), look.color == PAGE)
        } else {
            (worst_contrast(look), in_its_own_fill(look))
        };
        let Some(worst) = worst else { continue };
        let floor = if OWN_WORDS.contains(stencil) || DONE.contains(master) { FAINT } else { floor };
        let seen = || seen_contrast(s.document().expect("a drawing"), *id, look.color);
        if (own || worst < floor) && seen().is_none_or(|seen| seen < floor) {
            found.unreadable.push(format!(
                "{template} ({units}){label}: {stencil}/{master} has {:?} on {:?} (stops {:?}), {worst:.2}:1",
                look.color,
                look.fill,
                look.fx.gradient.as_ref().map(|g| g.stops.iter().map(|s| s.colour).collect::<Vec<_>>())
            ));
        }
    }
}

/// The starts of the sweep, in the order of the templates: every bundled template whose page selects a theme, each of its starts in each unit system. A page with no
/// theme takes no colour from the theme's lists, and a stencil seen with the same theme and variants on an earlier start is not dropped again: the colours are the same. No session is made.
fn themed_starts() -> Vec<Start> {
    let mut seen = std::collections::BTreeSet::new();
    let mut starts = Vec::new();
    for template in diacraft_engine::template::templates() {
        for start in template.variants() {
            let Some(theme) = start.page.theme else { continue };
            let fresh: Vec<&'static str> = start.stencils.iter().copied().filter(|st| seen.insert((theme, *st))).collect();
            if !fresh.is_empty() {
                starts.push(Start { template: template.id, units: start.units.word().to_owned(), label: format!(", {theme:?}"), fresh });
            }
        }
    }
    starts
}

/// The masters of `stencils` that the Shapes window lists and shows, each as `(stencil, master)`.
fn masters_of_the_stencils(stencils: &[&'static str]) -> Vec<(&'static str, &'static str)> {
    stencils
        .iter()
        .filter_map(|&stencil| diacraft_engine::stencil::builtin_stencil(stencil).map(|spec| (stencil, spec)))
        .flat_map(|(stencil, spec)| spec.listed().filter(|m| !m.is_hidden()).map(move |master| (stencil, master.id)))
        .collect()
}

/// The pieces of the sweep, in the order of the starts: each stencil that a start opens, cut into pieces of [`PIECE`] masters. A stencil with a master that follows another stays whole, so
/// that what it follows is on the drawing.
fn pieces() -> Vec<Piece> {
    let mut pieces = Vec::new();
    for start in themed_starts() {
        for &stencil in &start.fresh {
            let masters = masters_of_the_stencils(&[stencil]);
            let follows = masters.iter().any(|(_, master)| diacraft_engine::schedule::seams::follows_another(master));
            let size = if follows { masters.len().max(1) } else { PIECE };
            for held in masters.chunks(size) {
                pieces.push(Piece { template: start.template, units: start.units.clone(), label: start.label.clone(), masters: held.to_vec() });
            }
        }
    }
    pieces
}

/// The sweep of the pieces of one part: every master of each is dropped with a word typed on it, and the words must read on what they stand on.
fn the_words_of_the_masters_of_a_part_read_on_the_shapes_fill(part: usize) {
    let mut found = Sweep::default();
    for piece in pieces().iter().skip(part).step_by(START_PARTS) {
        sweep_start(piece.template, &piece.units, &piece.label, &piece.masters, READABLE, &mut found);
    }
    let Sweep { checked, refused, groups, unreadable } = found;
    assert!(checked > 0, "part {part} opens masters");
    assert!(refused.is_empty(), "{} masters of {} are refused by no rule of theirs:\n{}", refused.len(), checked + refused.len(), refused.join("\n"));
    eprintln!("part {part}: {checked} masters, {groups} of them groups whose words the picture was asked of");
    assert!(unreadable.is_empty(), "{} of {checked} shapes draw their words where they cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}

#[test]
fn the_parts_of_the_sweep_hold_every_start_once_and_the_masters_of_hundreds() {
    assert_eq!(TESTED_PARTS, (0..START_PARTS).collect::<Vec<_>>(), "a test for each part of the sweep");
    let pieces = pieces();
    assert!(pieces.len() >= START_PARTS, "{} pieces for {START_PARTS} parts: a part holds none", pieces.len());
    let masters: usize = themed_starts().iter().map(|start| masters_of_the_stencils(&start.fresh).len()).sum();
    assert_eq!(pieces.iter().map(|piece| piece.masters.len()).sum::<usize>(), masters, "the pieces hold each master of each start once");
    assert!(masters > 300, "the themed templates open hundreds of masters: {masters}");
}

/// The same sweep on the Directional Map, whose page has no theme: its signs keep white words of their own (M13), which must stand on a dark sign. No theme's colour of
/// words is at stake there, so only [`FAINT`] is asked.
#[test]
fn on_the_directional_map_the_words_of_every_master_it_opens_read_on_what_they_stand_on() {
    let template = diacraft_engine::template::templates().iter().find(|t| t.id == "directional_map").expect("the Directional Map template");
    let mut found = Sweep::default();
    for start in template.variants() {
        sweep_start(template.id, start.units.word(), "", &masters_of_the_stencils(start.stencils), FAINT, &mut found);
    }
    let Sweep { checked, refused, unreadable, .. } = found;
    assert!(checked > 100 && refused.is_empty(), "the Directional Map opens its map stencils: {checked} checked, refused: {refused:?}");
    assert!(unreadable.is_empty(), "{} of {checked} shapes draw their words where they cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}
