//! `docs/commands/clipboard.md` "Text pasted into shapes": text pasted while shapes are selected goes into each of them, as its words.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, ShapeType};

use crate::draw::scan::find_named;
use crate::draw::{Problem, data_graphic, layers, text_edit, typing_target};

/// The shapes a paste of text writes into, each with its place, and why the others stay as they are.
type Targets = (Vec<(u32, ShapeRef)>, Vec<String>);

/// The shapes of page `page` that a paste of text writes into when `selected` are the shapes selected, each with its place, and the words of why the others stay as they are, as typing on them
/// says it. A guide holds no text and does not count, and a shape that is not on the page is passed over.
pub(crate) fn text_targets(doc: &Document, page: u32, selected: &[u32]) -> Result<Targets, Problem> {
    let mut seen = HashSet::new();
    let named: Vec<u32> = selected.iter().copied().filter(|id| seen.insert(*id)).collect();
    let found = find_named(doc, page, &seen)?;
    let mut held = HashSet::new();
    let holders: Vec<u32> = named
        .iter()
        .filter_map(|id| {
            let shape = found.get(id).and_then(|at| doc.shape(at)).filter(|shape| shape.kind != ShapeType::Guide)?;
            // Only a group may send the words elsewhere: a paste into many plain shapes looks for none of them twice.
            Some(if shape.kind == ShapeType::Group { typing_target(doc, page, *id) } else { *id })
        })
        .filter(|holder| held.insert(*holder))
        .collect();
    let places = find_named(doc, page, &held)?;
    let locked: HashMap<u32, _> = layers::locked_of(doc, page, &holders, usize::MAX)?.into_iter().collect();
    let (mut targets, mut refused) = (Vec::new(), Vec::new());
    for id in holders {
        let Some(at) = places.get(&id) else { continue };
        let of_graphic = doc.shape(at).is_some_and(|shape| data_graphic::is_member(doc, shape));
        let why = locked
            .get(&id)
            .map(|layer| layers::locked_words(id, layer))
            .or_else(|| {
                of_graphic
                    .then(|| format!(crate::said!("shape {id} is part of a data graphic, whose words come from the data of its shape"), id = id))
            })
            .or_else(|| text_edit::text_edit_refusal_at(doc, at));
        match why {
            Some(why) => refused.push(why),
            None => targets.push((id, at.clone())),
        }
    }
    Ok((targets, refused))
}
