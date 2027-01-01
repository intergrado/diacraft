//! The Layout and Routing tab of the Page Setup dialog.
//!
//! It reads `page.routing` when the dialog opens and works on the dialog's draft: OK adds one `page.set_routing` and one `connector.line_jumps`,
//! each with only what the person changed, to the dialog's one `command.batch`, and Cancel and Escape send nothing. Its groups are Routing,
//! Line jumps and Other. Network is no entry of the Style list, and a new Style routes again the connectors that follow the page.
//! Spacing... opens the Spacing dialog (`routing_spacing.rs`), whose OK puts its four groups in the draft, and the preview
//! (`routing_preview.rs`) is routed with the draft's choices. Lengths are lengths on paper, shown in millimetres on a page whose
//! scale is given in a metric unit and in inches otherwise. `docs/commands/connectors.md`, "The Layout and Routing tab", gives the rules.

mod base;
mod shown;
mod view;

pub(super) use shown::Shown;
pub(super) use view::tab;

use base::Base;

use diacraft_engine::draw::RouteStyle;
use diacraft_i18n::{filled, n_, nc_, text, tl};
use serde_json::{Map, Value, json};

use super::routing_preview::{Inputs, Look, Preview};
use super::routing_spacing::Spacing;
use crate::panes::measure::{number_text, parse_length, read_number, regional, universal};

/// How many groups of two lengths the Spacing dialog has.
pub(super) const GROUPS: usize = 4;

/// The keys of the four groups in `page.routing` and `page.set_routing`, and their captions in the Spacing dialog.
pub(super) const GROUP_KEYS: [&str; GROUPS] = ["between_shapes", "connector_to_connector", "shape_size", "connector_to_shape"];
pub(super) const GROUP_NAMES: [&str; GROUPS] =
    [n_!("Space between shapes"), n_!("Connector to connector"), n_!("Average shape size"), n_!("Connector to shape")];

/// The most a jump's size is (`LineJumpFactorX` and `Y`: 0 to 10).
const MOST_SIZE: f64 = 10.0;

/// The tip of the Direction list while it is greyed: which styles take one.
const DIRECTION_TIP: &str = n_!("A direction is for the Organization Chart, Flowchart, Tree and Simple styles.");

/// The words under the Other group and in the tip of each box: DiaCraft keeps `PlowCode` and does nothing with it yet, and splits connectors by `PageShapeSplit`.
const OTHER_NOTE: &str = n_!("DiaCraft does not move shapes away on a drop yet; it keeps that setting with the page.");
const PLOW_TIP: &str = n_!(
    "Kept as the page's setting. DiaCraft does not move shapes aside when one is dropped, moved or resized, so this box changes nothing on the page yet."
);
const SPLIT_TIP: &str = n_!(
    "A shape dropped or moved onto a connector of this page splits it in two and goes between the two parts. Clear the box to keep the page's connectors whole."
);

const STYLES: [Row; 9] = [
    row("right_angle", n_!("Right Angle")),
    row("straight", nc_!("dialog.routing", "Straight")),
    row("centre_to_centre", n_!("Center to Center")),
    row("flowchart", n_!("Flowchart")),
    row("tree", n_!("Tree")),
    row("org_chart", n_!("Organization Chart")),
    row("simple", n_!("Simple")),
    row("simple_horizontal_vertical", n_!("Simple Horizontal-Vertical")),
    row("simple_vertical_horizontal", n_!("Simple Vertical-Horizontal")),
];

const FLOWS: [Row; 4] = [
    row("top_to_bottom", n_!("Top to Bottom")),
    row("bottom_to_top", n_!("Bottom to Top")),
    row("left_to_right", n_!("Left to Right")),
    row("right_to_left", n_!("Right to Left")),
];

const SIMPLE_WAYS: [Row; 4] = [
    row("top_to_bottom", n_!("Top to Bottom")),
    row("bottom_to_top", n_!("Bottom to Top")),
    row("left_to_right", n_!("Left to Right")),
    row("right_to_left", n_!("Right to Left")),
];

const SEPARATE: [Row; 4] = [
    row("unrelated", n_!("Unrelated lines")),
    row("all", n_!("All lines")),
    row("none", n_!("No lines")),
    row("by_style", n_!("Using routing style")),
];

const OVERLAP: [Row; 4] =
    [row("related", n_!("Related lines")), row("all", n_!("All lines")), row("none", n_!("No lines")), row("by_style", n_!("Using routing style"))];
const APPEARANCE: [Row; 2] = [row("straight", nc_!("dialog.routing", "Straight")), row("curved", n_!("Curved"))];

const JUMP_TO: [Row; 6] = [
    coded("0", nc_!("dialog.routing", "None"), 0),
    coded("1", n_!("Horizontal Lines"), 1),
    coded("2", n_!("Vertical Lines"), 2),
    // i18n: Which lines draw the jumps where two cross: the line whose route was worked out last.
    coded("3", n_!("Last Routed Line"), 3),
    // i18n: Which lines draw the jumps where two cross: the line drawn last.
    coded("4", n_!("Last Displayed Line"), 4),
    // i18n: Which lines draw the jumps where two cross: the line drawn first.
    coded("5", n_!("First Displayed Line"), 5),
];

const JUMP_STYLES: [Row; 9] = [
    coded("arc", n_!("Arc"), 0),
    coded("gap", n_!("Gap"), 2),
    coded("square", nc_!("dialog.routing", "Square"), 3),
    coded("sides2", n_!("2 Sides"), 4),
    coded("sides3", n_!("3 Sides"), 5),
    coded("sides4", n_!("4 Sides"), 6),
    coded("sides5", n_!("5 Sides"), 7),
    coded("sides6", n_!("6 Sides"), 8),
    coded("sides7", n_!("7 Sides"), 9),
];

/// A row of a list: the word the commands take, the words the list shows and, for the jump lists, the cell's code.
#[derive(Clone, Copy)]
struct Row {
    word: &'static str,
    label: &'static str,
    code: u32,
}

/// The Layout and Routing tab's draft, over what the page said when the dialog opened.
pub(super) struct Routing {
    base: Base,
    pub(super) shown: Shown,
    style: &'static str,
    direction: &'static str,
    separate: &'static str,
    overlap: &'static str,
    appearance: &'static str,
    jump_to: &'static str,
    jump_style: &'static str,
    /// The two size boxes, as typed: Vertical (`LineJumpFactorY`) and Horizontal (`LineJumpFactorX`), and what each held when the dialog opened.
    vertical: String,
    horizontal: String,
    /// The last number each box held that was one: the slider shows it while the text is not.
    sliders: (f64, f64),
    sizes_at_open: (String, String),
    plow: bool,
    split: bool,
    /// The four groups as typed, and as they were when the dialog opened (a box that still says what it said is not looked at again).
    pub(super) spacing: [(String, String); GROUPS],
    spacing_at_open: [(String, String); GROUPS],
    /// The Spacing dialog, while it is open.
    pub(super) dialog: Option<Spacing>,
    preview: Preview,
}

pub(super) type Seen = Vec<(String, egui::Rect, bool)>;

impl Routing {
    /// What page `page` says of its routing, as a draft; `paper_unit` is the unit of the page's scale on paper. `None` when the engine does not answer.
    pub(super) fn read(session: &mut diacraft_engine::Session, page: u32, paper_unit: &str) -> Option<Routing> {
        let answer = session.execute("page.routing", &json!({"page": page})).ok()?;
        Some(Routing::from_base(Base::of(&answer)?, Shown::of(paper_unit)))
    }

    /// The draft of a page that says `base`. **A page whose `RouteStyle` is 9 shows no style**: the list has no Network, so the Style field is blank with nothing marked
    /// and Direction is blank and greyed, while the first row of the list stands for every other word it does not have, **in the draft and in what it is compared with**, so
    /// that a list the person did not touch never sends a word of its own.
    fn from_base(mut base: Base, shown: Shown) -> Routing {
        // The two Simple variants were the Simple style's Level First and Upright First: a page that holds one shows the style it is now.
        let variant = match (base.style.as_str(), base.direction.as_deref()) {
            ("simple", Some("level_first")) => Some("simple_horizontal_vertical"),
            ("simple", Some("upright_first")) => Some("simple_vertical_horizontal"),
            _ => None,
        };
        if let Some(variant) = variant {
            base.style = variant.to_owned();
        }
        // The Network style is no entry of the list: its page keeps the engine's word, so that the draft and the page agree and OK without touching Style sends nothing.
        let network = base.style == "network";
        if !network {
            base.style = known(&STYLES, &base.style, "right_angle").to_owned();
        }
        base.separate = known(&SEPARATE, &base.separate, "unrelated").to_owned();
        base.overlap = known(&OVERLAP, &base.overlap, "by_style").to_owned();
        base.appearance = known(&APPEARANCE, &base.appearance, "straight").to_owned();
        let ways = directions(&base.style);
        let direction = base.direction.as_deref().and_then(|d| find(ways, d)).map_or("top_to_bottom", |r| r.word);
        base.direction = (!ways.is_empty()).then(|| direction.to_owned());
        let spacing = base.spacing.map(|(x, y)| (shown.text(x), shown.text(y)));
        let (vertical, horizontal) = (number_text(base.factor_y), number_text(base.factor_x));
        Routing {
            style: if network { "network" } else { known(&STYLES, &base.style, "right_angle") },
            direction,
            separate: known(&SEPARATE, &base.separate, "unrelated"),
            overlap: known(&OVERLAP, &base.overlap, "by_style"),
            appearance: known(&APPEARANCE, &base.appearance, "straight"),
            jump_to: JUMP_TO.get(usize::try_from(base.jump_to()).unwrap_or(0)).map_or("0", |r| r.word),
            jump_style: JUMP_STYLES.iter().find(|r| r.code == base.jump_style()).map_or("arc", |r| r.word),
            sliders: (base.factor_y, base.factor_x),
            sizes_at_open: (vertical.clone(), horizontal.clone()),
            vertical,
            horizontal,
            plow: base.plow,
            split: base.split,
            spacing_at_open: spacing.clone(),
            spacing,
            dialog: None,
            preview: Preview::default(),
            shown,
            base,
        }
    }

    /// The direction the draft's style has, if it takes one.
    fn direction_now(&self) -> Option<&'static str> {
        (!directions(self.style).is_empty()).then_some(self.direction)
    }

    /// After the style was changed: a direction the new style does not take starts over from the top.
    fn restyled(&mut self) {
        if !directions(self.style).iter().any(|r| r.word == self.direction) {
            self.direction = "top_to_bottom";
        }
    }

    /// The style the draft says, as the engine reads it.
    fn route_style(&self) -> RouteStyle {
        let (style, direction) = engine_words(self.style, self.direction_now());
        RouteStyle::choose(Some(style), direction, RouteStyle::RightAngle).unwrap_or(RouteStyle::RightAngle)
    }

    /// A length typed in a box, in inches, if it is one: more than 0.
    pub(super) fn length(&self, text: &str) -> Option<f64> {
        parse_length(text, self.shown.unit()).ok().filter(|n| n.is_finite() && *n > 0.0)
    }

    /// What the preview shows: the draft's choices, and its lengths (the page's own for a box that does not say a length now).
    fn inputs(&self) -> Inputs {
        let pair = |group: usize| -> (f64, f64) {
            let held = self.base.spacing.get(group).copied().unwrap_or((0.125, 0.125));
            let typed = self.spacing.get(group);
            (typed.and_then(|(x, _)| self.length(x)).unwrap_or(held.0), typed.and_then(|(_, y)| self.length(y)).unwrap_or(held.1))
        };
        let size_of = |text: &str, last: f64| jump_size(text).unwrap_or(last);
        Inputs {
            style: self.route_style(),
            curved: self.appearance == "curved",
            clearance: pair(group("connector_to_shape")),
            between: pair(group("between_shapes")),
            spacing: pair(group("connector_to_connector")),
            jump_to: find(&JUMP_TO, self.jump_to).map_or(0, |r| r.code),
            look: Look::of_code(find(&JUMP_STYLES, self.jump_style).map_or(0, |r| r.code)),
            sizes: (size_of(&self.horizontal, self.sliders.1), size_of(&self.vertical, self.sliders.0)),
        }
    }

    /// The commands OK adds: a `page.set_routing` and a `connector.line_jumps`, each only with what the person changed. A box that is no good is a refusal with words.
    pub(super) fn commands(&self, page: u32) -> Result<Vec<(&'static str, Value)>, String> {
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        let routing = self.routing_params()?;
        if !routing.is_empty() {
            let mut params = routing;
            params.insert("page".to_owned(), json!(page));
            out.push(("page.set_routing", Value::Object(params)));
        }
        let jumps = self.jump_params()?;
        if !jumps.is_empty() {
            let mut params = jumps;
            params.insert("page".to_owned(), json!(page));
            out.push(("connector.line_jumps", Value::Object(params)));
        }
        Ok(out)
    }

    fn routing_params(&self) -> Result<Map<String, Value>, String> {
        let mut params = Map::new();
        let now = self.direction_now();
        if self.base.style != self.style || self.base.direction.as_deref() != now {
            let (style, direction) = engine_words(self.style, now);
            params.insert("style".to_owned(), json!(style));
            if let Some(direction) = direction {
                params.insert("direction".to_owned(), json!(direction));
            }
        }
        for (key, now, was) in [
            ("separate", self.separate, self.base.separate.as_str()),
            ("overlap", self.overlap, self.base.overlap.as_str()),
            ("appearance", self.appearance, self.base.appearance.as_str()),
        ] {
            if now != was {
                params.insert(key.to_owned(), json!(now));
            }
        }
        for (key, now, was) in [("plow", self.plow, self.base.plow), ("split", self.split, self.base.split)] {
            if now != was {
                params.insert(key.to_owned(), json!(now));
            }
        }
        for (group, key) in GROUP_KEYS.iter().enumerate() {
            let mut pair = Map::new();
            for (axis, name) in ["x", "y"].into_iter().enumerate() {
                if let Some(inches) = self.changed_length(group, axis)? {
                    pair.insert(name.to_owned(), json!(inches));
                }
            }
            if !pair.is_empty() {
                params.insert((*key).to_owned(), Value::Object(pair));
            }
        }
        Ok(params)
    }

    /// The length of box `axis` (0 across, 1 up) of group `group`, in paper inches, if the person changed it: a box that says what it said is not looked at, and one that was changed and
    /// is no length more than 0 is a refusal.
    fn changed_length(&self, group: usize, axis: usize) -> Result<Option<f64>, String> {
        let (Some(typed), Some(opened), Some(held)) = (self.spacing.get(group), self.spacing_at_open.get(group), self.base.spacing.get(group)) else {
            return Ok(None);
        };
        let (text, was, base) = if axis == 0 { (&typed.0, &opened.0, held.0) } else { (&typed.1, &opened.1, held.1) };
        if text.trim() == was.trim() {
            return Ok(None);
        }
        let inches = self.length(text).ok_or_else(|| length_words(group, axis))?;
        Ok(((inches - base).abs() > 1.0e-9).then_some(inches))
    }

    fn jump_params(&self) -> Result<Map<String, Value>, String> {
        let mut params = Map::new();
        let code = find(&JUMP_TO, self.jump_to).map_or(0, |r| r.code);
        if code != self.base.jump_to() {
            params.insert("code".to_owned(), json!(code));
        }
        let style = find(&JUMP_STYLES, self.jump_style).map_or(0, |r| r.code);
        if style != self.base.jump_style() {
            params.insert("style".to_owned(), json!(style));
        }
        for (key, text, was, base) in [
            ("factor_y", &self.vertical, &self.sizes_at_open.0, self.base.factor_y),
            ("factor_x", &self.horizontal, &self.sizes_at_open.1, self.base.factor_x),
        ] {
            if text.trim() == was.trim() {
                continue;
            }
            let value = jump_size(text).ok_or_else(|| format!("Vertical size and Horizontal size are numbers from 0 to {MOST_SIZE}."))?;
            if (value - base).abs() > 1.0e-9 {
                params.insert(key.to_owned(), json!(value));
            }
        }
        Ok(params)
    }

    /// What the window reports of the tab: the draft, the Spacing dialog if it is open, and the preview.
    pub(super) fn state_json(&self) -> Value {
        let groups = |spacing: &[(String, String); GROUPS]| -> Value {
            let mut map = Map::new();
            for (key, (x, y)) in GROUP_KEYS.iter().zip(spacing) {
                map.insert((*key).to_owned(), json!([universal(x), universal(y)]));
            }
            Value::Object(map)
        };
        json!({
            "style": find(&STYLES, self.style).map(|r| r.word),
            "direction": self.direction_now(),
            "directionEnabled": !directions(self.style).is_empty(),
            "separate": self.separate,
            "overlap": self.overlap,
            "appearance": self.appearance,
            "jumps": {"to": self.jump_to.parse::<u32>().unwrap_or(0), "style": self.jump_style, "vertical": universal(&self.vertical), "horizontal": universal(&self.horizontal)},
            "other": {"plow": self.plow, "split": self.split},
            "unit": self.shown.word(),
            "spacing": groups(&self.spacing),
            "spacingDialog": self.dialog.as_ref().map(|d| groups(&d.boxes)),
            "preview": self.preview.state_json(),
        })
    }
}

/// The place of group `key` in the order above, so that a reader names a group instead of counting it.
fn group(key: &str) -> usize {
    GROUP_KEYS.iter().position(|k| *k == key).unwrap_or(GROUPS)
}

const fn row(word: &'static str, label: &'static str) -> Row {
    Row { word, label, code: 0 }
}

const fn coded(word: &'static str, label: &'static str, code: u32) -> Row {
    Row { word, label, code }
}

/// The row of `rows` that says `word`.
fn find(rows: &'static [Row], word: &str) -> Option<&'static Row> {
    rows.iter().find(|r| r.word == word)
}

/// The word of `rows` that `word` is, or `otherwise` when the engine says one the list does not have.
fn known(rows: &'static [Row], word: &str, otherwise: &'static str) -> &'static str {
    find(rows, word).map_or(otherwise, |r| r.word)
}

/// The directions a style takes: none for Right Angle, Straight, Network, Center to Center and the two Simple variants.
fn directions(style: &str) -> &'static [Row] {
    match style {
        "simple" => &SIMPLE_WAYS,
        "org_chart" | "flowchart" | "tree" => &FLOWS,
        _ => &[],
    }
}

/// The words `page.set_routing` takes for a style of the list: the two Simple variants write what Level First and Upright First wrote
/// before they became styles of their own (codes 21 and 22).
fn engine_words(style: &'static str, direction: Option<&'static str>) -> (&'static str, Option<&'static str>) {
    match style {
        "simple_horizontal_vertical" => ("simple", Some("level_first")),
        "simple_vertical_horizontal" => ("simple", Some("upright_first")),
        other => (other, direction),
    }
}

/// The words of a refusal of a box of the spacing groups.
pub(super) fn length_words(group: usize, axis: usize) -> String {
    let name = text(GROUP_NAMES.get(group).copied().unwrap_or(n_!("Spacing")));
    let side = if axis == 0 { tl!("Horizontal") } else { tl!("Vertical") };
    let form = tl!("{group}, {side}: type a length more than 0, such as {example} (a number takes the unit of the box, or give one: 1 cm).");
    filled(form, &[("group", name), ("side", side), ("example", &regional("0.25 in"))])
}

/// A jump size typed in a box: a number from 0 to 10.
fn jump_size(text: &str) -> Option<f64> {
    read_number(text).filter(|v| (0.0..=MOST_SIZE).contains(v))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/routing/tests.rs"]
mod tests;
