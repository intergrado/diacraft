//! A connector's path style: right angle, straight or curved (`docs/commands/connectors.md`
//! "Connector styles" and "The page's routing settings").
//!
//! A connector reads its own `ShapeRouteStyle` and `ConLineRouteExt`, or the page's `RouteStyle` and `LineRouteExt` where its own is 0
//! ([`connector_style`]): style 2 is straight, appearance 2 on any other style is curved (`rows.rs`, `rows/cubic.rs`), anything else right angle,
//! and centre to centre (16), which Straight writes, is one straight stretch. [`RouteStyle`] holds the 22 codes ([`route_style_of`], [`RouteStyle::code`],
//! [`RouteStyle::family`], [`RouteStyle::direction`]); a directional style draws as right angle and leans ([`lean_of`]). The Connectors menu's three
//! choices are [`StyleChoice`].

mod flow;
mod route_style;
mod style_choice;
mod way;

pub use flow::Flow;
pub use route_style::RouteStyle;
pub use style_choice::StyleChoice;

pub(crate) use way::Way;

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};

use crate::draw::connector_split::is_connector;
use crate::draw::glue::lay_anew;
use crate::draw::read::Reader;
use crate::draw::route::Dir;
use crate::draw::route::routing::followers;
use crate::draw::scan;
use crate::draw::{Problem, write_cells};
use crate::stencil::number_text;

/// What a connector draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathStyle {
    RightAngle,
    Straight,
    Curved,
    /// `ShapeRouteStyle` 16, which Straight writes: one straight stretch between the ends; a figure drawn along a line of this style keeps its rows.
    CentreToCentre,
}

/// A style apart from its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    RightAngle,
    Straight,
    OrgChart,
    Flowchart,
    Tree,
    Network,
    CentreToCentre,
    Simple,
}

/// What a connector's cells say of its style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectorStyle {
    /// What it draws.
    pub draws: PathStyle,
    /// The routing style it follows, with its direction.
    pub route: RouteStyle,
    /// Whether the style is the connector's own (`ShapeRouteStyle` is not 0) and not the page's.
    pub own: bool,
}

impl Family {
    /// The words of the styles, as an error lists them.
    const LIST: &'static str = "right_angle, straight, org_chart, flowchart, tree, network, centre_to_centre or simple";

    const fn word(self) -> &'static str {
        match self {
            Family::RightAngle => "right_angle",
            Family::Straight => "straight",
            Family::OrgChart => "org_chart",
            Family::Flowchart => "flowchart",
            Family::Tree => "tree",
            Family::Network => "network",
            Family::CentreToCentre => "centre_to_centre",
            Family::Simple => "simple",
        }
    }

    /// The style a word names: the spellings of the dialog (`Organization Chart`, `Center to Center`) too.
    fn of_word(word: &str) -> Option<Family> {
        Some(match word {
            "right_angle" => Family::RightAngle,
            "straight" => Family::Straight,
            "org_chart" | "organization_chart" | "organisation_chart" => Family::OrgChart,
            "flowchart" => Family::Flowchart,
            "tree" => Family::Tree,
            "network" => Family::Network,
            "centre_to_centre" | "center_to_center" => Family::CentreToCentre,
            "simple" => Family::Simple,
            _ => return None,
        })
    }

    const fn of(style: RouteStyle) -> Family {
        match style {
            RouteStyle::RightAngle => Family::RightAngle,
            RouteStyle::Straight => Family::Straight,
            RouteStyle::OrgChart(_) => Family::OrgChart,
            RouteStyle::Flowchart(_) => Family::Flowchart,
            RouteStyle::Tree(_) => Family::Tree,
            RouteStyle::Network => Family::Network,
            RouteStyle::CentreToCentre => Family::CentreToCentre,
            RouteStyle::Simple(_) | RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst => Family::Simple,
        }
    }

    /// The style of this family flowing as `way` says. `named` is whether the call named the style (and not only its direction), which words the refusal of a direction the style
    /// does not take.
    fn with(self, way: Option<Way>, named: bool) -> Result<RouteStyle, String> {
        let fixed = |style: RouteStyle| match way {
            None => Ok(style),
            Some(_) if named => Err(format!("the style `{}` takes no direction: leave `direction` out", self.word())),
            Some(_) => Err(format!("the style it has now, `{}`, takes no direction: give a `style` that does", self.word())),
        };
        let flowing = |make: fn(Flow) -> RouteStyle| match way {
            None => Ok(make(Flow::TopToBottom)),
            Some(Way::Flow(flow)) => Ok(make(flow)),
            Some(other) => Err(format!("`{}` is a direction of the simple style only", other.word())),
        };
        match self {
            Family::RightAngle => fixed(RouteStyle::RightAngle),
            Family::Straight => fixed(RouteStyle::Straight),
            Family::Network => fixed(RouteStyle::Network),
            Family::CentreToCentre => fixed(RouteStyle::CentreToCentre),
            Family::OrgChart => flowing(RouteStyle::OrgChart),
            Family::Flowchart => flowing(RouteStyle::Flowchart),
            Family::Tree => flowing(RouteStyle::Tree),
            Family::Simple => match way {
                Some(Way::LevelFirst) => Ok(RouteStyle::SimpleLevelFirst),
                Some(Way::UprightFirst) => Ok(RouteStyle::SimpleUprightFirst),
                _ => flowing(RouteStyle::Simple),
            },
        }
    }
}

/// A cell of the connector, or the page's own cell where the connector's is 0.
fn effective(reader: &Reader<'_>, page: u32, sheet: &SheetRef, own: &str, page_cell: &str) -> f64 {
    let held = reader.number(sheet, own);
    if held != 0.0 { held } else { reader.number(&SheetRef::Page(page), page_cell) }
}

fn is(value: f64, number: f64) -> bool {
    (value - number).abs() < 0.5
}

/// What the connector `sheet` draws.
pub(crate) fn path_style(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> PathStyle {
    path_style_and_lean(reader, page, sheet).0
}

/// What the connector `sheet` draws, and the way it leans when it goes round a shape: the flow of its routing style, for one that draws right angles and
/// for a curved one, whose curve runs along the right-angle route. A straight and a centre-to-centre one go round nothing.
pub(crate) fn path_style_and_lean(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> (PathStyle, Option<Dir>) {
    let style = effective(reader, page, sheet, "ShapeRouteStyle", "RouteStyle");
    let appearance = effective(reader, page, sheet, "ConLineRouteExt", "LineRouteExt");
    match style_of(style, appearance) {
        drawn @ (PathStyle::RightAngle | PathStyle::Curved) => (drawn, lean_of(route_style_of(style))),
        drawn @ (PathStyle::Straight | PathStyle::CentreToCentre) => (drawn, None),
    }
}

/// What a connector draws whose route style is `style` and whose appearance is `appearance`, each the connector's own or, where that is 0, the page's.
pub(crate) fn style_of(style: f64, appearance: f64) -> PathStyle {
    match route_style_of(style) {
        RouteStyle::CentreToCentre => PathStyle::CentreToCentre,
        RouteStyle::Straight => PathStyle::Straight,
        _ if is(appearance, 2.0) => PathStyle::Curved,
        _ => PathStyle::RightAngle,
    }
}

/// Whether a connector whose `ShapeRouteStyle` is `code` is one straight leg: straight (2), or centre to centre (16), which Straight writes.
pub(crate) fn is_one_leg(code: f64) -> bool {
    matches!(route_style_of(code), RouteStyle::Straight | RouteStyle::CentreToCentre)
}

/// The value cell edit for a whole number.
fn number(n: f64) -> CellEdit {
    CellEdit::Value(Value::from_text(&number_text(n)))
}

/// Gives connectors `ids` the cells of `choice` and routes them again; a hand edit (`ConFixedCode` 3) is undone. → how many connectors changed. A shape
/// that is not a connector is an error and nothing changes. A connector that has the style already, and no hand edit, is left alone.
pub(crate) fn set_connector_style(doc: &mut Document, page: u32, ids: &[u32], choice: StyleChoice) -> Result<usize, Problem> {
    set_connector_cells(doc, page, ids, choice.cells())
}

/// Gives connectors `ids` the routing style `style` (organization chart, flowchart, tree, network, centre to centre, simple, or one of the three of the menu) with straight
/// legs, and routes them again as [`set_connector_style`] does: `ShapeRouteStyle` is its code and `ConLineRouteExt` 1. → how many connectors changed.
pub(crate) fn set_connector_route_style(doc: &mut Document, page: u32, ids: &[u32], style: RouteStyle) -> Result<usize, Problem> {
    set_connector_cells(doc, page, ids, (f64::from(style.code()), 1.0))
}

/// The cells `ShapeRouteStyle` and `ConLineRouteExt` of connectors `ids` made `(style, appearance)`, a hand edit undone, and the connectors routed again from the sides of the style.
fn set_connector_cells(doc: &mut Document, page: u32, ids: &[u32], (style, appearance): (f64, f64)) -> Result<usize, Problem> {
    let before = doc.clone();
    let (_, found) = scan::named(doc, page, ids)?;
    let mut writes = Vec::new();
    let mut changed: Vec<u32> = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            let sheet = SheetRef::Shape(at.clone());
            if !reader.is_one_d(&sheet) || !is_connector(&reader, &sheet) {
                return Err(Problem::bad(format!("shape {id} is not a connector")));
            }
            let held = |name: &str| reader.number(&sheet, name);
            let mut differs = false;
            for (name, wanted) in [("ShapeRouteStyle", style), ("ConLineRouteExt", appearance)] {
                if !is(held(name), wanted) || held(name) == 0.0 {
                    writes.push((sheet.clone(), CellAddr::direct(name), number(wanted)));
                    differs = true;
                }
            }
            if is(held("ConFixedCode"), 3.0) {
                writes.push((sheet.clone(), CellAddr::direct("ConFixedCode"), number(0.0)));
                differs = true;
            }
            if differs {
                changed.push(*id);
            }
        }
    }
    if changed.is_empty() {
        return Ok(0);
    }
    write_cells(doc, writes)?;
    lay_anew(doc, &before, page, &changed)?;
    Ok(changed.len())
}

/// Writes `ShapeRouteStyle` and `ConLineRouteExt`, those given, on connectors `ids`, each only where the connector holds another number, undoes a hand edit of each one
/// written and routes it again. → the `ID`s written. A shape that is not a connector is an error and nothing changes.
pub(crate) fn set_connector_look(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    style: Option<f64>,
    appearance: Option<f64>,
) -> Result<Vec<u32>, Problem> {
    let before = doc.clone();
    let (_, found) = scan::named(doc, page, ids)?;
    let mut writes = Vec::new();
    let mut changed: Vec<u32> = Vec::new();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            let sheet = SheetRef::Shape(at.clone());
            if !reader.is_one_d(&sheet) || !is_connector(&reader, &sheet) {
                return Err(Problem::bad(format!("shape {id} is not a connector")));
            }
            let held = |name: &str| reader.number(&sheet, name);
            let mut differs = false;
            for (name, wanted) in [("ShapeRouteStyle", style), ("ConLineRouteExt", appearance)] {
                if let Some(wanted) = wanted
                    && !is(held(name), wanted)
                {
                    writes.push((sheet.clone(), CellAddr::direct(name), number(wanted)));
                    differs = true;
                }
            }
            if differs {
                if is(held("ConFixedCode"), 3.0) {
                    writes.push((sheet.clone(), CellAddr::direct("ConFixedCode"), number(0.0)));
                }
                changed.push(*id);
            }
        }
    }
    if !changed.is_empty() {
        write_cells(doc, writes)?;
        lay_anew(doc, &before, page, &changed)?;
    }
    Ok(changed)
}

/// Gives the page the style `choice`, as the Connectors menu does with nothing selected: [`restyle_page`].
pub(crate) fn set_page_style(doc: &mut Document, page: u32, choice: StyleChoice) -> Result<(usize, bool), Problem> {
    restyle_page(doc, page, choice.cells())
}

/// Gives the page a routing style with its direction, which the menu does not have: `RouteStyle` is its code and `LineRouteExt` 1, as [`restyle_page`] does.
pub(crate) fn set_page_route_style(doc: &mut Document, page: u32, style: RouteStyle) -> Result<(usize, bool), Problem> {
    restyle_page(doc, page, (f64::from(style.code()), 1.0))
}

/// Gives the page's cells the style and the appearance of `cells`, for new connectors, and lays the connectors there that take their look from the page by them ([`lay_anew`]). → how many connectors
/// those are, and whether a cell of the page changed.
fn restyle_page(doc: &mut Document, page: u32, cells: (f64, f64)) -> Result<(usize, bool), Problem> {
    let before = doc.clone();
    if !set_page_cells(doc, page, cells)? {
        return Ok((0, false));
    }
    let ids = restyled(&before, doc, page, |reader, sheet| (route_style(reader, page, sheet), path_style(reader, page, sheet)))?;
    if !ids.is_empty() {
        lay_anew(doc, &before, page, &ids)?;
    }
    Ok((ids.len(), true))
}

/// Lays anew the connectors of page `page` that follow another routing style than in `before`, after an edit that wrote cells and worked them out: a line whose own `ShapeRouteStyle` was typed, and
/// where the page's `RouteStyle` was, every line that follows it.
pub(crate) fn lay_restyled(doc: &mut Document, before: &Document, page: u32) -> Result<(), Problem> {
    let ids = restyled(before, doc, page, |reader, sheet| route_style(reader, page, sheet))?;
    if ids.is_empty() {
        return Ok(());
    }
    let written = doc.clone();
    lay_anew(doc, &written, page, &ids)
}

/// Whether the cell at `addr` is one of the two that say a routing style, a connector's and a page's.
pub(crate) fn says_a_route_style(addr: &CellAddr) -> bool {
    addr.section.is_none() && matches!(addr.cell.as_str(), "ShapeRouteStyle" | "RouteStyle")
}

/// The connectors of the page that may take a new path ([`followers`]) and whose `look` is another in `doc` than in `before`, the same page with other cells: one with a look of its own keeps it where
/// the page's changed, and one whose look is the same, as Right Angle leaves a page with no style, keeps its route.
fn restyled<L: PartialEq>(before: &Document, doc: &Document, page: u32, look: impl Fn(&Reader<'_>, &SheetRef) -> L) -> Result<Vec<u32>, Problem> {
    let was = Reader::new(before);
    followers(doc, page, |now, sheet| look(&was, sheet) != look(now, sheet))
}

/// The page's `RouteStyle` and `LineRouteExt` made `(style, appearance)`. → whether a cell changed.
fn set_page_cells(doc: &mut Document, page: u32, (style, appearance): (f64, f64)) -> Result<bool, Problem> {
    crate::draw::require_page(doc, page)?;
    let sheet = SheetRef::Page(page);
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        for (name, wanted) in [("RouteStyle", style), ("LineRouteExt", appearance)] {
            let held = reader.number(&sheet, name);
            if !is(held, wanted) || held == 0.0 {
                writes.push((sheet.clone(), CellAddr::direct(name), number(wanted)));
            }
        }
    }
    if writes.is_empty() {
        return Ok(false);
    }
    write_cells(doc, writes)?;
    Ok(true)
}

/// What a page's default style is, as the Connectors menu names it: the page's `RouteStyle` and `LineRouteExt`, 0 being a right angle.
pub fn page_style(doc: &Document, page: u32) -> StyleChoice {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Page(page);
    let (style, appearance) = (reader.number(&sheet, "RouteStyle"), reader.number(&sheet, "LineRouteExt"));
    if is_one_leg(style) {
        StyleChoice::Straight
    } else if is(appearance, 2.0) {
        StyleChoice::Curved
    } else {
        StyleChoice::RightAngle
    }
}

// ---- the routing styles -------------------------------------------------------------------------------------------

/// The words of a command, in one case with `_` between: `Left-To-Right` and `left to right` are `left_to_right`.
fn normal(text: &str) -> String {
    text.trim().to_ascii_lowercase().replace(['-', ' '], "_")
}

/// The style a `RouteStyle` or `ShapeRouteStyle` cell says: the code nearest the number, and **right angle for a 0** (the default), **for a number outside 0 to 22 or
/// between two codes, and for one that is no number** (such a value is kept as the cell holds it and read by the cell's range).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the nearest whole number is checked from 0 to 22")]
pub fn route_style_of(code: f64) -> RouteStyle {
    let nearest = code.round();
    if !(code.is_finite() && (code - nearest).abs() < 0.5 && (0.0..=22.0).contains(&nearest)) {
        return RouteStyle::RightAngle;
    }
    // (`nearest` is a whole number from 0 to 22 here: the cast loses nothing.)
    match nearest as u8 {
        2 => RouteStyle::Straight,
        3 => RouteStyle::OrgChart(Flow::TopToBottom),
        4 => RouteStyle::OrgChart(Flow::LeftToRight),
        5 => RouteStyle::Flowchart(Flow::TopToBottom),
        6 => RouteStyle::Flowchart(Flow::LeftToRight),
        7 => RouteStyle::Tree(Flow::TopToBottom),
        8 => RouteStyle::Tree(Flow::LeftToRight),
        9 => RouteStyle::Network,
        10 => RouteStyle::OrgChart(Flow::BottomToTop),
        11 => RouteStyle::OrgChart(Flow::RightToLeft),
        12 => RouteStyle::Flowchart(Flow::BottomToTop),
        13 => RouteStyle::Flowchart(Flow::RightToLeft),
        14 => RouteStyle::Tree(Flow::BottomToTop),
        15 => RouteStyle::Tree(Flow::RightToLeft),
        16 => RouteStyle::CentreToCentre,
        17 => RouteStyle::Simple(Flow::TopToBottom),
        18 => RouteStyle::Simple(Flow::LeftToRight),
        19 => RouteStyle::Simple(Flow::BottomToTop),
        20 => RouteStyle::Simple(Flow::RightToLeft),
        21 => RouteStyle::SimpleLevelFirst,
        22 => RouteStyle::SimpleUprightFirst,
        _ => RouteStyle::RightAngle,
    }
}

/// The way a routing style leans ("direction is a lean, not a rule"): the flow of an organization chart, a flowchart, a tree and a simple style that has one (the codes
/// 3 to 8, 10 to 15 and 17 to 20), and none for the others.
fn lean_of(style: RouteStyle) -> Option<Dir> {
    match style {
        RouteStyle::OrgChart(flow) | RouteStyle::Flowchart(flow) | RouteStyle::Tree(flow) | RouteStyle::Simple(flow) => Some(flow.way()),
        _ => None,
    }
}

/// The routing style a connector follows: its own `ShapeRouteStyle`, or the page's `RouteStyle` where its own is 0.
pub(crate) fn route_style(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> RouteStyle {
    route_style_of(effective(reader, page, sheet, "ShapeRouteStyle", "RouteStyle"))
}

/// The style of connector `id` on a page. A page or a shape that is not there and a shape that is not a connector are refused in words.
pub fn connector_style(doc: &Document, page: u32, id: u32) -> Result<ConnectorStyle, Problem> {
    crate::draw::require_page(doc, page)?;
    let reader = Reader::new(doc);
    let at = reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
    let sheet = SheetRef::Shape(at);
    if !reader.is_one_d(&sheet) {
        return Err(Problem::bad(format!("shape {id} is not a connector")));
    }
    Ok(ConnectorStyle {
        draws: path_style(&reader, page, &sheet),
        route: route_style(&reader, page, &sheet),
        own: reader.number(&sheet, "ShapeRouteStyle") != 0.0,
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/style/tests.rs"]
mod tests;
