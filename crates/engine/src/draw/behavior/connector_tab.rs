//! The Behavior dialog's Connector tab as cells: Style and Direction (`ShapeRouteStyle`), Appearance (`ConLineRouteExt`), Reroute
//! (`ConFixedCode`) and the line jumps of the connector (`ConLineJumpCode`, `ConLineJumpStyle`). Each list has its own cell, **0 being the page's** (Reroute's 0 is
//! Freely). A list that is not asked writes nothing, and a list that reads what is asked writes nothing.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, ShapeRef, SheetRef};

use crate::draw::connector_split::is_connector;
use crate::draw::read::Reader;
use crate::draw::{JumpChange, Problem, Reroute, RouteStyle, ask_route_growth, route_style_of, set_connector_look, set_line_jumps, set_reroute};

/// The words of the line jump styles, each at its `ConLineJumpStyle`.
pub(crate) const JUMP_STYLE_WORDS: [&str; 10] = ["page_default", "arc", "gap", "square", "sides2", "sides3", "sides4", "sides5", "sides6", "sides7"];

/// The words of *Add line jumps*, each at its `ConLineJumpCode`.
pub(crate) const JUMP_ADD_WORDS: [&str; 5] = ["as_page", "never", "always", "other", "neither"];

/// The words of the appearance list, each at its `ConLineRouteExt`.
pub(crate) const APPEARANCE_WORDS: [&str; 3] = ["page_default", "straight", "curved"];

/// What the lists of the Connector tab read of one connector: each the connector's own cell. `None` for a cell that holds a number no entry of the list has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Values {
    /// `page_default`, or the word of the style (the two Simple variants have words of their own).
    pub route_style: &'static str,
    /// The direction of a style that takes one.
    pub direction: Option<&'static str>,
    pub appearance: Option<&'static str>,
    pub reroute: &'static str,
    pub jump_add: Option<&'static str>,
    pub jump_style: Option<&'static str>,
}

/// What a call asks of the lists: each that is set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// A word of the style list, checked by the caller.
    pub route_style: Option<String>,
    /// A word of a direction, checked by the caller.
    pub direction: Option<String>,
    /// `ConLineRouteExt`.
    pub appearance: Option<u8>,
    pub reroute: Option<Reroute>,
    /// `ConLineJumpCode`.
    pub jump_add: Option<u8>,
    /// `ConLineJumpStyle`.
    pub jump_style: Option<u8>,
}

/// The writes one call asks of the connectors, grouped by what each group is given, so that a connector is written once.
#[derive(Default)]
pub(super) struct Jobs {
    /// `(ShapeRouteStyle, ConLineRouteExt)` to the connectors that get them.
    looks: BTreeMap<(Option<u8>, Option<u8>), Vec<u32>>,
    reroute: Vec<u32>,
    /// `(ConLineJumpCode, ConLineJumpStyle)` to the connectors that get them.
    jumps: BTreeMap<(Option<u8>, Option<u8>), Vec<u32>>,
}

impl Jobs {
    /// Notes what `change` asks of the connector `id` that reads `now`, leaving out each list that reads it already. `Err` says why it cannot be asked of it.
    pub(super) fn add(&mut self, id: u32, now: &Values, change: &Change) -> Result<(), String> {
        let code = style_code(change, now)?;
        let style = code.filter(|code| style_words(f64::from(*code)) != (now.route_style, now.direction));
        let appearance = change.appearance.filter(|a| now.appearance != APPEARANCE_WORDS.get(usize::from(*a)).copied());
        if style.is_some() || appearance.is_some() {
            self.looks.entry((style, appearance)).or_default().push(id);
        }
        if change.reroute.is_some_and(|mode| mode.word() != now.reroute) {
            self.reroute.push(id);
        }
        let add = change.jump_add.filter(|a| now.jump_add != JUMP_ADD_WORDS.get(usize::from(*a)).copied());
        let jump = change.jump_style.filter(|a| now.jump_style != JUMP_STYLE_WORDS.get(usize::from(*a)).copied());
        if add.is_some() || jump.is_some() {
            self.jumps.entry((add, jump)).or_default().push(id);
        }
        Ok(())
    }

    /// Writes what was noted, the style first, so that a chosen Reroute is kept, and routes again what a look changed. → the `ID`s written.
    pub(super) fn apply(self, doc: &mut Document, page: u32, change: &Change) -> Result<BTreeSet<u32>, Problem> {
        let mut written = BTreeSet::new();
        if !self.looks.is_empty() || !self.jumps.is_empty() {
            ask_route_growth(page);
        }
        for ((style, appearance), ids) in self.looks {
            written.extend(set_connector_look(doc, page, &ids, style.map(f64::from), appearance.map(f64::from))?);
        }
        if let Some(mode) = change.reroute
            && !self.reroute.is_empty()
        {
            set_reroute(doc, page, &self.reroute, mode)?;
            written.extend(self.reroute);
        }
        for ((add, style), ids) in self.jumps {
            let jumps = JumpChange { code: add.map(u32::from), style: style.map(u32::from), ..JumpChange::default() };
            set_line_jumps(doc, page, Some(&ids), &jumps)?;
            written.extend(ids);
        }
        Ok(written)
    }
}

/// What the lists read of the shape at `at`, `None` for a shape that is no connector.
pub(super) fn read(reader: &Reader<'_>, at: &ShapeRef) -> Option<Values> {
    let sheet = SheetRef::Shape(at.clone());
    if !reader.is_one_d(&sheet) || !is_connector(reader, &sheet) {
        return None;
    }
    let number = |name: &str| reader.number(&sheet, name);
    let (route_style, direction) = style_words(number("ShapeRouteStyle"));
    Some(Values {
        route_style,
        direction,
        appearance: word_at(&APPEARANCE_WORDS, number("ConLineRouteExt")),
        reroute: Reroute::from_code(number("ConFixedCode")).word(),
        jump_add: word_at(&JUMP_ADD_WORDS, number("ConLineJumpCode")),
        jump_style: word_at(&JUMP_STYLE_WORDS, number("ConLineJumpStyle")),
    })
}

/// The word of `words` at the whole number `value`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole and in the list")]
fn word_at(words: &[&'static str], value: f64) -> Option<&'static str> {
    if !(value.is_finite() && value.fract() == 0.0 && (0.0..10.0).contains(&value)) {
        return None;
    }
    words.get(value as usize).copied()
}

/// The words of a `ShapeRouteStyle`: the page's for 0, else the style and its direction.
fn style_words(code: f64) -> (&'static str, Option<&'static str>) {
    if code.abs() < 0.5 {
        return ("page_default", None);
    }
    let style = route_style_of(code);
    match (style.family(), style.direction()) {
        ("simple", Some("level_first")) => ("simple_horizontal_vertical", None),
        ("simple", Some("upright_first")) => ("simple_vertical_horizontal", None),
        words => words,
    }
}

/// The `ShapeRouteStyle` the change asks of a connector that reads `now`, `None` when it asks nothing of the style.
fn style_code(change: &Change, now: &Values) -> Result<Option<u8>, String> {
    if change.route_style.is_none() && change.direction.is_none() {
        return Ok(None);
    }
    let style = change.route_style.as_deref().unwrap_or(now.route_style);
    if style == "page_default" {
        return match change.direction {
            Some(_) => Err("Page Default takes no direction: leave `direction` out, or give a `route_style` that takes one".to_owned()),
            None => Ok(Some(0)),
        };
    }
    let (family, own) = match style {
        "simple_horizontal_vertical" => ("simple", Some("level_first")),
        "simple_vertical_horizontal" => ("simple", Some("upright_first")),
        other => (other, None),
    };
    if own.is_some() && change.direction.is_some() {
        return Err(format!("the style `{style}` takes no `direction`"));
    }
    let kept = now.direction.filter(|_| now.route_style == style);
    let direction = own.or(change.direction.as_deref()).or(kept);
    RouteStyle::choose(Some(family), direction, RouteStyle::RightAngle).map(|chosen| Some(chosen.code()))
}
