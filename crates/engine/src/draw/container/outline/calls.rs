//! A part of a structure that an earlier version drew takes the calls of the theme (`docs/commands/themes.md`), as a shape that follows no style takes the `Theme` style.
//!
//! **A cell that holds exactly the colour DiaCraft gave it becomes the call, and a cell of any other colour was a person's and stays.** A part that holds the numbers of a theme, or a look with a heading
//! for one, is of today: whatever colour it holds, a person chose it. So a part is asked once, and what a person picks afterwards stays, the colour DiaCraft gave it among them.

mod heading;

use diacraft_doc::{Cell, CellAddr, Document, Lookup, Owner, RowKey, Shape, ShapeRef, ShapeType, Value};

use self::heading::Heading;
use super::super::lists::{Role, Structure};
use super::super::page::Page;
use super::super::settings::number_cell;
use crate::draw::{Problem, shape_mut};
use crate::formatting::Rgb;
use crate::stencil::container::{
    BAR_INK, BAR_TEXT, GRADIENT, INK, PHASE_BAR_STYLE, PHASE_STYLE, POOL_LANE_STYLE, POOL_STYLE, STYLE_ROW, StyleSpec, fills_its_bar, find_style,
    reference, words_on_a_bar,
};
use crate::stencil::swimlane::{self, BPMN_POOL_ROW, EDGE_INK, POOL, ROLE_ROW};
use crate::stencil::theme_call::{self, Asks, FILL_NUMBER, Quick, holds_only};

/// The look of a part whose heading an earlier version left open, and the same look with a heading that takes the fill of a theme.
const OPEN_LOOKS: [(&str, &StyleSpec); 3] = [(PHASE_STYLE.id, &PHASE_BAR_STYLE), ("strip-centre", &POOL_STYLE), ("frame-centre", &POOL_LANE_STYLE)];

/// What a part is by its own rows.
struct Held {
    style: Option<&'static StyleSpec>,
    role: Option<Role>,
    of_a_pool: bool,
}

/// What a part takes: its cells, and the look its heading is drawn in from now on.
struct Taken {
    path: Vec<u32>,
    cells: Vec<(CellAddr, Cell)>,
    heading: Option<&'static StyleSpec>,
}

impl Held {
    /// The rows of `shape`, a part with no master; `None` for any other shape.
    fn of(shape: &Shape) -> Option<Held> {
        if shape.del || shape.master.is_some() || !matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified) {
            return None;
        }
        let (style, role) = (own_text(shape, STYLE_ROW), own_text(shape, ROLE_ROW));
        let style = style.and_then(find_style);
        (style.is_some() || role.is_some()).then(|| Held {
            style,
            role: role.map(Role::from_word),
            of_a_pool: role == Some(POOL) || own_text(shape, BPMN_POOL_ROW).is_some(),
        })
    }

    /// Whether the part was drawn before a theme reached its kind.
    fn is_from_before(&self, shape: &Shape) -> bool {
        let of_today = [&PHASE_BAR_STYLE, &POOL_STYLE, &POOL_LANE_STYLE].iter().any(|look| self.style.is_some_and(|style| style.id == look.id));
        !of_today && shape.sheet.cell(FILL_NUMBER).is_none()
    }

    /// The Quick Style of the kind: a pool's parts and a list have the first of the variant, which is the `Theme` style's own.
    fn quick(&self) -> Option<Quick> {
        match self.role {
            _ if self.of_a_pool => None,
            Some(Role::Frame | Role::Lane | Role::Phase) => Some(swimlane::QUICK),
            Some(Role::Lanes | Role::Phases) => None,
            _ => Some(reference::QUICK),
        }
    }

    /// The look with a heading for a theme that stands for the look of the part, where an earlier version left it open.
    fn heading(&self) -> Option<&'static StyleSpec> {
        let style = self.style?;
        let has_one = self.of_a_pool || self.role == Some(Role::Phase);
        OPEN_LOOKS.iter().find(|(open, _)| has_one && *open == style.id).map(|(_, look)| *look)
    }
}

/// Whether `shape` is a part of a structure that DiaCraft drew before a theme reached its kind, so that it is to be asked ([`take`]).
pub(crate) fn is_from_before(shape: &Shape) -> bool {
    Held::of(shape).is_some_and(|held| held.is_from_before(shape))
}

/// Whether the flowchart or the pool `s` was drawn before a theme reached its kind and none has been put on it: no part of it asks a theme. A part added to it is drawn as the others are.
pub(in crate::draw::container) fn is_all_from_before(page: &Page<'_>, s: &Structure) -> Result<bool, Problem> {
    let mut parts: Vec<u32> = s.frame.into_iter().collect();
    parts.extend(page.list_members_of(s.lanes)?);
    if let Some(phases) = s.phases {
        parts.extend(page.list_members_of(phases)?);
    }
    page.work.charge(parts.len())?;
    let of_today = |id: &u32| {
        let shape = page.shape_ref(*id).and_then(|at| page.doc.shape(&at));
        shape.is_some_and(|shape| Held::of(shape).is_some_and(|held| !held.is_from_before(shape)))
    };
    Ok(!parts.iter().any(of_today))
}

/// Gives a part whose look a command puts on it anew the numbers of its kind, where it holds none.
pub(in crate::draw::container) fn number(shape: &mut Shape) {
    let Some(quick) = Held::of(shape).filter(|held| held.is_from_before(shape)).and_then(|held| held.quick()) else { return };
    let mut counted = shape.counted_sheet();
    for (name, cell) in quick.cells() {
        // (A direct cell of a sheet can always be set.)
        let _ = counted.set_cell(&CellAddr::direct(name), cell);
    }
}

/// The text that the shape's own `User` row `name` holds.
fn own_text<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    let user = shape.sheet.sections.iter().find(|section| section.name.as_str() == "User")?;
    let row = user.rows.iter().find(|row| row.name.as_deref().is_some_and(|held| held.eq_ignore_ascii_case(name)))?;
    row.cells.get("Value")?.value.as_ref().map(|value| value.text().trim())
}

/// The parts at `places` of page `page` that an earlier version drew take the calls of the theme. → whether any did. The page is worked out by the caller.
pub(crate) fn take(doc: &mut Document, page: u32, places: &[Vec<u32>]) -> Result<bool, Problem> {
    let mut taken: Vec<Taken> = Vec::new();
    for path in places {
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let Some(shape) = doc.shape(&at) else { continue };
        let Some(held) = Held::of(shape).filter(|held| held.is_from_before(shape)) else { continue };
        let cells = calls_for(shape, &held);
        if !cells.is_empty() {
            taken.push(Taken { path: path.clone(), cells, heading: held.heading().filter(|_| is_open(shape)) });
        }
    }
    let headings = headings_of(doc, page, &taken)?;
    for (part, heading) in taken.iter().zip(headings) {
        {
            let shape = shape_mut(doc, page, &part.path).ok_or_else(|| Problem::failed("a shape went away"))?;
            number(shape);
            let mut counted = shape.counted_sheet();
            for (addr, cell) in &part.cells {
                counted.set_cell(addr, cell.clone()).map_err(|e| Problem::failed(e.to_string()))?;
            }
        }
        if let Some(heading) = heading {
            heading.put(doc, page, &part.path)?;
        }
    }
    Ok(!taken.is_empty())
}

/// The cells of `shape` that hold exactly the colours DiaCraft gives a part of its kind, as the calls that take their place, and with them the 0 that keeps a theme's gradient off a body.
fn calls_for(shape: &Shape, held: &Held) -> Vec<(CellAddr, Cell)> {
    let is = |cell: Option<&Cell>, own: Rgb| cell.is_some_and(|cell| holds_only(cell, own));
    let mut cells = Vec::new();
    let line = [EDGE_INK, INK].into_iter().find(|own| is(shape.sheet.cell("LineColor"), *own));
    let is_list = matches!(held.role, Some(Role::Lanes | Role::Phases));
    if let Some(own) = line.filter(|_| !is_list) {
        cells.push((CellAddr::direct("LineColor"), theme_call::call(Asks::Line, own)));
    }
    let filled = held.style.is_some_and(fills_its_bar);
    if filled && is(shape.sheet.cell("FillForegnd"), BAR_INK) {
        cells.push((CellAddr::direct("FillForegnd"), theme_call::call(Asks::Fill, BAR_INK)));
        let words = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
        if let Lookup::Found(cell) = shape.sheet.lookup(&words)
            && holds_only(cell, BAR_TEXT)
        {
            cells.push((words, words_on_a_bar()));
        }
    }
    let is_body = is_list || held.style.is_some_and(|style| style.tint);
    if is_body && !is_open(shape) && shape.sheet.cell(GRADIENT).is_none() {
        cells.push((CellAddr::direct(GRADIENT), number_cell(0.0)));
    }
    cells
}

/// Whether the shape holds a `FillPattern` of 0 as a plain number: what an open part has that nobody filled.
fn is_open(shape: &Shape) -> bool {
    let pattern = shape.sheet.cell("FillPattern").filter(|cell| cell.formula.text().is_none_or(|text| text.trim() == "0"));
    pattern.and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(0.0)
}

/// The headings that the parts `taken` have drawn anew, in their order. The shapes of one list, the page's or a group's, are read once.
fn headings_of(doc: &Document, page: u32, taken: &[Taken]) -> Result<Vec<Option<Heading>>, Problem> {
    let mut read: Option<(&[u32], Page<'_>)> = None;
    let mut headings = Vec::with_capacity(taken.len());
    for part in taken {
        let (Some(style), Some((_, parent))) = (part.heading, part.path.split_last()) else {
            headings.push(None);
            continue;
        };
        if read.as_ref().is_none_or(|(of, _)| *of != parent) {
            read = Some((parent, Page::read_in(doc, page, parent)?));
        }
        let at = ShapeRef { owner: Owner::Page(page), path: part.path.clone() };
        let heading = match (&read, doc.shape(&at)) {
            (Some((_, list)), Some(shape)) if list.shape_ref(shape.id).as_ref() == Some(&at) => Heading::of(list, shape, style)?,
            _ => None,
        };
        headings.push(heading);
    }
    Ok(headings)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/container/outline/calls/tests.rs"]
mod tests;
