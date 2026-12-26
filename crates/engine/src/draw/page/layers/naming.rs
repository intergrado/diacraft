//! Joining layers by name: the join of a shape dropped from a stencil or from the Document Stencil, and of each of its members, to the layers its master
//! shape lists. A list of layers is not taken from the master, so the drop writes it. The layer a name or a row stands for on the page
//! is [`Arrivals`]'s to say.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, Resolver, ShapeRef, SheetRef, Value};

use super::arrivals::{Arrivals, Joined};
use super::arriving::{Arriving, repeated_universals};
use super::table::layers_of_sheet;
use super::{Layer, MemberBudget, member_text, shape_layers_worked};
use crate::draw::page::written::write_joined;
use crate::draw::worked::Worked;
use crate::draw::{Problem, below, require_shape_indexed};
use crate::text::shown;

/// The most layer names one [`join_named`] call reads: a master names two at most, and a list past this is cut.
const MAX_JOINED_NAMES: usize = 16;

/// The layers of one master's table, and those of its universal names that stand twice.
struct MasterTable {
    layers: Vec<Layer>,
    repeated: HashSet<String>,
}

/// The tables of the masters that the shapes list layers of, and each such shape with its master and the numbers it lists.
type Listed = (BTreeMap<u32, MasterTable>, Vec<(ShapeRef, u32, Vec<u32>)>);

/// Puts the shape `id` of `page` on the page's layers named `names`, as well as the layers it is on: what a drop of a master that names layers does.
///
/// * A name is matched with the page's layers in any letter case (the exact name first), by `Name` or `NameUniv` ([`Arrivals::layer_for`]); a layer the page lacks is made with
///   a new layer's values.
/// * A locked layer takes no new member: it is passed over. So is a name a layer cannot have and a layer a full table has no room for.
/// * With nothing to join, nothing is written, so a caller's [`join_active`] still puts a shape with no list on the active layers.
///
/// → words for each name passed over, which a command tells; nothing fails for them. A shape that is not on the page is refused.
pub(crate) fn join_named(doc: &mut Document, page: u32, id: u32, names: &[&str]) -> Result<Vec<String>, Problem> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let at = require_shape_indexed(doc, page, id)?;
    let mut arrivals = Arrivals::on(doc, page)?;
    let mut wanted: BTreeSet<u32> = BTreeSet::new();
    let mut passed = Vec::new();
    let who = format!("shape {id}");
    for name in names.iter().take(MAX_JOINED_NAMES) {
        wanted.extend(joined(&mut arrivals, &Arriving::named(name), &who, &mut passed)?);
    }
    if wanted.is_empty() {
        return Ok(passed);
    }
    let made = arrivals.write(doc)?;
    let Some(shape) = doc.shape(&at) else { return Err(Problem::failed("the shape went away")) };
    let sheet = || SheetRef::Shape(at.clone());
    let held: BTreeSet<u32> = shape_layers_worked(&Worked::new(doc), sheet, shape, &mut MemberBudget::default())?.into_iter().collect();
    let mut writes = Vec::new();
    if shape.sheet.cell("LayerMember").is_none() || !wanted.is_subset(&held) {
        let next: BTreeSet<u32> = held.union(&wanted).copied().collect();
        writes.push((SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&next)))));
    }
    write_joined(doc, page, made, writes)?;
    Ok(passed)
}

/// Puts the new instance `id` of `page`, and every shape below it, on the page's layers that its master shape lists, in one write → words for what was passed over, one for
/// each layer. A layer the page lacks is made with the name, the universal name and the settings of the master's. A shape that has a list of its own keeps it.
pub(crate) fn join_master_layers(doc: &mut Document, page: u32, id: u32) -> Result<Vec<String>, Problem> {
    let (tables, asked) = listed_by_masters(doc, page, id)?;
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let mut arrivals = Arrivals::on(doc, page)?;
    let (mut passed, mut writes) = (Vec::new(), Vec::new());
    // A layer passed over once is not asked for again: one word for a locked layer, however many members list it.
    let mut not_joined = BTreeSet::new();
    for (at, master, listed) in asked {
        let Some(table) = tables.get(&master) else { continue };
        let mut on = BTreeSet::new();
        for layer in listed.iter().filter_map(|ix| table.layers.iter().find(|layer| layer.ix == *ix)).take(MAX_JOINED_NAMES) {
            let key = (layer.name.clone(), layer.name_univ.clone());
            if not_joined.contains(&key) {
                continue;
            }
            match joined(&mut arrivals, &Arriving::of(layer, &table.repeated), "the new shape", &mut passed)? {
                Some(ix) => {
                    on.insert(ix);
                }
                None => {
                    not_joined.insert(key);
                }
            }
        }
        if !on.is_empty() {
            writes.push((SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&on)))));
        }
    }
    let made = arrivals.write(doc)?;
    write_joined(doc, page, made, writes)?;
    Ok(passed)
}

/// For the instance `id` of `page` and every shape below it that has no list of its own: the layers its master shape lists, of the master's own table. A shape whose master
/// shape lists none, or has no master shape, is left out.
fn listed_by_masters(doc: &Document, page: u32, id: u32) -> Result<Listed, Problem> {
    let top = require_shape_indexed(doc, page, id)?;
    let mut shapes = below(doc, &top);
    shapes.insert(0, top);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let mut budget = MemberBudget::default();
    let mut tables: BTreeMap<u32, MasterTable> = BTreeMap::new();
    let mut asked = Vec::new();
    for at in shapes {
        if doc.shape(&at).is_none_or(|shape| shape.sheet.cell("LayerMember").is_some()) {
            continue;
        }
        let Ok(Some(step)) = res.master_step(&at) else { continue };
        let Some(of) = doc.shape(&step.shape) else { continue };
        let listed = shape_layers_worked(&worked, || SheetRef::Shape(step.shape.clone()), of, &mut budget)?;
        if listed.is_empty() {
            continue;
        }
        tables.entry(step.master).or_insert_with(|| master_table(doc, step.master));
        asked.push((at, step.master, listed));
    }
    Ok((tables, asked))
}

/// The number of the page's layer that `arriving` stands for. `None` where `who` does not join it, with words in `passed` that say why: the layer is locked, or the
/// page takes no layer of that name.
fn joined(arrivals: &mut Arrivals, arriving: &Arriving<'_>, who: &str, passed: &mut Vec<String>) -> Result<Option<u32>, Problem> {
    Ok(match arrivals.layer_for(arriving)? {
        Joined::On(ix) => Some(ix),
        Joined::Locked(name) => {
            passed.push(format!(
                crate::said!("layer \"{name}\" is locked, and a locked layer takes no new shape: {who} is not on it"),
                name = shown(&name, 64),
                who = who
            ));
            None
        }
        Joined::Refused(why) => {
            passed.push(format!(
                crate::said!("{who} is not on the layer \"{layer}\": {why}"),
                who = who,
                layer = shown(arriving.name(), 64),
                why = why.message
            ));
            None
        }
    })
}

/// The `Layer` section of master `master`, without the rows that say no name. A table past the most layers is read as empty.
fn master_table(doc: &Document, master: u32) -> MasterTable {
    let mut layers = layers_of_sheet(doc, &SheetRef::Master(master)).unwrap_or_default();
    layers.retain(|layer| !(layer.name.trim().is_empty() && layer.name_univ.trim().is_empty()));
    let repeated = repeated_universals(&layers);
    MasterTable { layers, repeated }
}
