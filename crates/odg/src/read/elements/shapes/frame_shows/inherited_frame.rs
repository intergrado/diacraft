//! A shape whose data says that the formulas of its frame are its master's.
//!
//! [`put_in`] gives the shape's data the cells that the item names, as those of a shape that carries them with their values, so that one judgement stands for both: where another program moved, sized or
//! turned the shape, the markup's number stands and the formula goes. The cells inherit from the start but for the place of the pin, which has the master's formula itself while the shape is judged:
//! that is worked out with the size of the markup (`ext::tier3::place_value`). It inherits from [`crate::ext::frame_as_master::settle`] on.
//!
//! A shape whose link to its master went with an outline that another program changed has nothing to inherit from, and neither has a cell whose formula names the shape of the master that it stood for.
//! Each of these takes the master's formula itself, by the names of the page ([`page_names`]): at once for an instance ([`InheritedFrame::end`]), and for the members of one when they are all read
//! ([`end_members`]).

mod page_names;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Shape, Value};

use super::shape_read::entry_of;
use super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::fingerprint::Key;
use crate::ext::frame_as_master::{self, CellFate, FrameAsMaster, FrameCell, HeldCell, LastSlot, NamedCells};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::ext::tier3::FRAME_TOLERANCE;
use crate::index::MasterLink;
use crate::paper::of_paper;
use crate::read::elements::shapes::Built;
use crate::read::kept::master_geometry::{FoundFrame, InstanceMember, MasterFrame};
use crate::read::{Reader, cost};
use crate::write::markup::lengths;

/// What a shape has from the frame of its master's shape, while the shape is judged.
pub(super) struct InheritedFrame {
    frame: Arc<MasterFrame>,
    /// The link that the shape had to its master.
    link: MasterLink,
    /// The cells that have their formulas from there.
    cells: NamedCells,
}

impl InheritedFrame {
    /// The number that the master's formula gives the cell `name`, where the shape has that formula.
    pub(super) fn masters_value(&self, name: &str) -> Option<f64> {
        let cell = FrameCell::of(name).filter(|cell| self.cells.holds(*cell))?;
        self.frame.cell(cell)?.value
    }

    fn end(self, r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
        let linked = state.shape.master.is_some() || state.shape.master_shape.is_some();
        if self.link.0.is_none() {
            let names = |cell: &FrameCell| self.frame.cell(*cell).is_some_and(|master| !master.names.is_empty());
            if linked && !FrameCell::ALL.iter().any(|cell| self.cells.holds(*cell) && names(cell)) {
                return Ok(());
            }
            let member = InstanceMember { id: state.id, frame: self.frame, cells: self.cells, linked };
            return state.cx.shared.master_geometry.note_member(r, member);
        }
        if linked {
            return Ok(());
        }
        let own = HashMap::from([(self.frame.id, state.id)]);
        let ended = InstanceMember { id: state.id, frame: self.frame, cells: self.cells, linked };
        end_cells(r, &mut state.sheet.cells, &ended, (&HashSet::new(), &own))?;
        // The pin of a member of a group is put back from here once the group has measured it.
        let pins = state.work.positions.as_mut().map(|positions| positions.pins.iter_mut());
        for (name, pin) in ["PinX", "PinY"].into_iter().zip(pins.into_iter().flatten()) {
            if let (Some(pin), Some(cell)) = (pin.as_mut(), state.sheet.cells.get(name)) {
                pin.clone_from(&cell.formula);
            }
        }
        Ok(())
    }
}

/// Puts the cells that the item of a shape names into its data `tier2`. Of an item that was written for another master, the values are put as numbers, and nothing is given back. The names of one that does
/// not fit its master are given back among the stale cells, so that none is written again.
pub(super) fn put_in(r: &mut Reader, state: &ShapeRead<'_, '_, '_, '_>, tier2: &mut Tier2) -> Result<(Option<InheritedFrame>, Vec<Key>), OdgError> {
    let mut stale = Vec::new();
    let Some(item) = tier2.frame_as_master.take() else { return Ok((None, stale)) };
    let link = (tier2.master, tier2.master_shape);
    // A line, a segment written as its outline and a shape of a flat drawing carry the formulas themselves.
    let one_d = state.sheet.cells.has_end("BeginX") || tier2.cells.has_end("BeginX");
    let found = if one_d || state.cx.package.is_none() { FoundFrame::Another } else { state.cx.shared.master_geometry.frame(link, &item) };
    let frame = match found {
        FoundFrame::Frame(frame) => Some(frame),
        FoundFrame::Another => {
            r.warn_counted("diacraft_stale", 1, || {
                "a shape's DiaCraft data says that the formulas of its place and size are its master's, and the master's are not in the file as they were then: the shape has numbers in their place"
                    .to_owned()
            });
            None
        }
        FoundFrame::Unreadable => {
            frame_as_master::unreadable(r);
            for held in &item.cells {
                let name = held.cell.name();
                r.take_model_bytes(cost::slot(size_of::<Key>()) + cost::held(name.len()))?;
                stale.push(Key::Cell(name.to_owned()));
            }
            return Ok((None, stale));
        }
    };
    let named = item.named();
    r.take_items(tier2.gone.len())?;
    tier2.gone.retain(|gone| !matches!(gone, Gone::Cell(name) if FrameCell::of(name).is_some_and(|cell| named.holds(cell))));
    for held in &item.cells {
        put_cell(r, state, (&item, held, frame.as_deref()), tier2)?;
    }
    Ok((frame.map(|frame| InheritedFrame { frame, link, cells: tier2.of_frame }), stale))
}

/// Ends the frame of a shape, which is judged and has its data on it: the master's formulas themselves for an instance whose link went, by the names of the page, and a note for the members of one that a
/// lost link may concern. Nothing for a shape with no item, or with one that was written for another master.
pub(super) fn end(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, frame: Option<InheritedFrame>) -> Result<(), OdgError> {
    frame.map_or(Ok(()), |frame| frame.end(r, state))
}

/// Puts one cell of an item into the data of its shape, `frame` being the master's when the item was written for it. A cell that the data carries stays as it is.
fn put_cell(
    r: &mut Reader,
    state: &ShapeRead<'_, '_, '_, '_>,
    (item, held, frame): (&FrameAsMaster, &HeldCell, Option<&MasterFrame>),
    tier2: &mut Tier2,
) -> Result<(), OdgError> {
    let (cell, name) = (held.cell, held.cell.name());
    let made = state.sheet.cells.get(name);
    // How far the value is from the middle of the side it is a place along, by the item's own size.
    let off = cell.side().and_then(|side| {
        let size = match item.value(side) {
            Some(text) => Value::from_text(text).number(),
            None => state.sheet.cells.get(side.name()).and_then(|made| made.value.as_ref()?.number()),
        };
        let place = held.value.as_deref().and_then(|text| Value::from_text(text).number())?;
        Some((place, size? / 2.0))
    });
    let placed = held.value.is_some() && !off.is_some_and(|(place, middle)| lengths::same(place, middle));
    let (formula, unit) = match CellFate::of(tier2.cells.contains_key(name), true, frame.is_some(), placed) {
        CellFate::Carried | CellFate::Markups => return Ok(()),
        CellFate::Number => (FormulaSlot::Absent, None),
        CellFate::Masters => {
            let Some(master) = frame.and_then(|frame| frame.cell(cell)) else { return Ok(()) };
            // A middle that the reader of the markup works out by the master's own formula is that already.
            let middle = off.is_some_and(|(place, middle)| (place - middle).abs() <= of_paper(FRAME_TOLERANCE));
            if middle && made.and_then(|made| made.formula.text()) == Some(&*master.formula.source) {
                tier2.of_frame = tier2.of_frame.then(cell).unwrap_or(tier2.of_frame);
                return Ok(());
            }
            let formula = if cell.side().is_some() { FormulaSlot::Local(Arc::clone(&master.formula)) } else { FormulaSlot::Inherit };
            (formula, master.unit.clone().filter(|_| cell.is_a_turn()))
        }
    };
    // One that stands in the place of the markup's own was charged as that one was put: the shape has one cell of a name.
    if made.is_none() {
        r.take_cells(1)?;
    }
    r.take_bytes(held.value.as_deref().map_or(0, str::len))?;
    tier2.of_frame = tier2.of_frame.then(cell).unwrap_or(tier2.of_frame);
    tier2.cells.insert(CellName::new(name), Cell { formula, value: held.value.as_deref().map(Value::from_text), unit, ..Cell::default() });
    Ok(())
}

/// Ends the cells of a shape that inherit formulas of its master's shape: one that has nothing to inherit from has the formula itself or its value alone ([`LastSlot`]). `lost` are the shapes of the
/// master for which a shape stood that lost its link, and `names` the shapes of the page that stand for each.
fn end_cells(
    r: &mut Reader,
    cells: &mut diacraft_doc::Cells,
    member: &InstanceMember,
    (lost, names): (&HashSet<u32>, &HashMap<u32, u32>),
) -> Result<(), OdgError> {
    for cell in FrameCell::ALL.into_iter().filter(|cell| member.cells.holds(*cell)) {
        // One that another program changed is a number already.
        let Some(held) = cells.get_mut(cell.name()).filter(|held| held.formula == FormulaSlot::Inherit) else { continue };
        let Some(master) = member.frame.cell(cell) else { continue };
        // One long formula of a master is looked through for each of its members.
        r.take_items(master.names.len())?;
        let names_lost = master.names.iter().any(|id| lost.contains(id));
        if LastSlot::of(member.linked, names_lost, false) == LastSlot::Inherited {
            continue;
        }
        let copy = page_names::by_page_names(r, &master.formula, &master.names, names)?;
        held.formula = match (LastSlot::of(member.linked, names_lost, copy.is_some()), copy) {
            (LastSlot::Own, Some(formula)) => FormulaSlot::Local(formula),
            _ => FormulaSlot::Absent,
        };
    }
    Ok(())
}

/// Ends the members of an instance, once every one of them is read and placed: where a member lost its link to the master, it and each cell that names what it stood for has the master's formula itself.
/// Each name is that of the first shape of the instance that stands for the master's by the links that the file says (`diacraft_doc::Resolver::rebind`).
pub(super) fn end_members(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let Some(master) = entry_of(state).and_then(|entry| entry.master) else { return Ok(()) };
    let (members, top) = state.cx.shared.master_geometry.take_members(master);
    let lost: HashSet<u32> = members.iter().filter(|member| !member.linked).map(|member| member.frame.id).collect();
    if lost.is_empty() {
        return Ok(());
    }
    r.take_items(members.len())?;
    let mut members: HashMap<u32, InstanceMember> = members.into_iter().map(|member| (member.id, member)).collect();
    let mut names: HashMap<u32, u32> = top.into_iter().map(|top| (top, state.id)).collect();
    let mut stack: Vec<&Shape> = state.work.members.iter().rev().map(|member: &Built| &member.shape).collect();
    while let Some(shape) = stack.pop() {
        r.take_items(1)?;
        if shape.del || shape.master.is_some() {
            continue;
        }
        if let Some(of) = shape.master_shape.or_else(|| members.get(&shape.id).map(|member| member.frame.id)) {
            names.entry(of).or_insert(shape.id);
        }
        stack.extend(shape.children.iter().rev().map(|child| &**child));
    }
    for member in &mut state.work.members {
        end_shape(r, &mut member.shape, &mut members, (&lost, &names))?;
    }
    Ok(())
}

/// Ends the cells of the shape, and of the shapes in it, that are among `members`. (It calls itself no deeper than groups are nested.)
fn end_shape(
    r: &mut Reader,
    shape: &mut Shape,
    members: &mut HashMap<u32, InstanceMember>,
    (lost, names): (&HashSet<u32>, &HashMap<u32, u32>),
) -> Result<(), OdgError> {
    if members.is_empty() {
        return Ok(());
    }
    r.take_items(1)?;
    if let Some(member) = members.remove(&shape.id) {
        end_cells(r, &mut Arc::make_mut(&mut shape.sheet).cells, &member, (lost, names))?;
    }
    for at in 0..shape.children.len() {
        if let Some(child) = shape.children.get_mut(at) {
            end_shape(r, Arc::make_mut(child), members, (lost, names))?;
        }
    }
    Ok(())
}
