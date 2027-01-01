//! The key of a group of the file: its name, which its element says, and by which DiaCraft's document file finds its data.

use std::sync::Arc;

use crate::write::changes::compare::{Pair, WORDS_GROUP_LINK};
use crate::write::elements::own::Tier2Delta;
use crate::write::{WriteError, WriteWork};

/// The name that a group's element says, and none for a group with no name.
type DrawnName = Option<Arc<str>>;

/// The `draw:name` that the save writes on a group of the file whose name changed (`Some(None)` takes the attribute out), and the delta of a shape that is no group.
///
/// A group's own data (its cells beyond what the markup says) belongs in DiaCraft's document file, by the page and the group's `draw:name`, whose entries are made from the
/// model: a change to it is that file's, and no edit of the group's element. **A save that writes another name writes the entries too**, so that the data is found by it and none is left under the old
/// one. The element says `NameU`, as that of a new group does. Refused in words: another link to a master, and a `Name` that is changed alone and is not the name that the element says.
///
/// **A group that stands for a master may have another `Name` alone**: the rename of the master gives it to each of its instances. The file has no place for it, so nothing is written of it, and the
/// file opened again gives the group its `NameU` as its `Name`, as it does for a new group with two names. Its master has the new name there, and the group names its master.
pub(in crate::write::changes::compare) fn group_key(
    pair: &Pair<'_>,
    group: bool,
    delta: Option<Tier2Delta>,
    work: &mut WriteWork,
) -> Result<(Option<DrawnName>, Option<Tier2Delta>), WriteError> {
    if !group {
        return Ok((None, delta));
    }
    let (was, now) = (pair.base.shape, pair.doc.shape);
    let name = (was.name_u != now.name_u).then(|| now.name_u.clone());
    let named_with_its_master = now.name.is_some() && (now.master.is_some() || now.master_shape.is_some());
    let alone = name.is_none() && was.name != now.name && now.name != now.name_u && !named_with_its_master;
    if alone || (was.master, was.master_shape) != (now.master, now.master_shape) {
        return Err(WriteError::Unsupported(WORDS_GROUP_LINK));
    }
    work.wrote_a_group |= name.is_some();
    Ok((name, None))
}
