//! The names that the shapes of a copy have from their masters, by which the formulas of the copies read one another.

use std::collections::HashMap;
use std::sync::Arc;

use super::{Contents, each_shape};
use crate::draw::Problem;

/// The name each shape copied that holds its master's name alone has, by its `ID`: a master of the copy is one the source's drawing gave it.
pub(super) fn plain_names(c: &Contents) -> Result<HashMap<u32, Arc<str>>, Problem> {
    let masters: HashMap<u32, String> = c.masters.iter().map(|m| (m.id, crate::draw::names::of_master(m))).collect();
    let mut plain = HashMap::new();
    for entry in &c.entries {
        each_shape(&entry.shape, |s| {
            if let (Some(master), Some(name)) = (s.master, &s.name)
                && masters.get(&master).is_some_and(|base| **base == **name)
            {
                plain.entry(s.id).or_insert_with(|| Arc::clone(name));
            }
            Ok(())
        })?;
    }
    Ok(plain)
}

/// The stem of the master of each shape copied that has no name of its own, by its `ID` (`Disc.7!` reads the instance of `ID` 7 of the master whose stem is `Disc`): a master of the
/// copy is one the source's drawing gave it.
pub(super) fn instance_stems(c: &Contents) -> Result<HashMap<u32, Arc<str>>, Problem> {
    let masters: HashMap<u32, Arc<str>> = c.masters.iter().filter_map(|m| Some((m.id, diacraft_calc::master_stem(m)?))).collect();
    let mut stems = HashMap::new();
    if masters.is_empty() {
        return Ok(stems);
    }
    for entry in &c.entries {
        each_shape(&entry.shape, |s| {
            if let (None, None, Some(stem)) = (&s.name_u, &s.name, s.master.and_then(|m| masters.get(&m))) {
                stems.entry(s.id).or_insert_with(|| Arc::clone(stem));
            }
            Ok(())
        })?;
    }
    Ok(stems)
}
