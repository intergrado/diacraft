//! A shape's names, and the attributes of the shape that an edit sets. A rename sets the name, the universal name and two attributes that say each name is the person's (`IsCustomName`,
//! `IsCustomNameU`). The element's `draw:name` is written from the name. The attributes ride with DiaCraft's data of the shape,
//! and so does the `UniqueID` by which the parts of a flowchart with lanes are known.

use std::sync::Arc;

use diacraft_doc::{RawAttrs, Shape};

use super::Tier2Delta;
use crate::ext::payload::Tier2;
use crate::ext::tier3::Natives;

/// The attributes that an edit sets: the two flags of a rename, and the `UniqueID` that an edit gives each part of a flowchart with lanes that has none (one of a drawing that an earlier version made).
const CARRIED: [&str; 3] = ["IsCustomName", "IsCustomNameU", "UniqueID"];

/// Whether the attributes of the two shapes differ in nothing but those that DiaCraft's data takes a change of ([`CARRIED`]).
pub(crate) fn same_attributes(old: &RawAttrs, new: &RawAttrs) -> bool {
    let kept = |raw: &'_ RawAttrs| raw.iter().filter(|(name, _)| !CARRIED.contains(name)).count();
    old == new || (kept(old) == kept(new) && old.iter().filter(|(name, _)| !CARRIED.contains(name)).all(|(name, v)| new.get(name) == Some(v)))
}

/// Whether what the data of a shape says of its names, its links to a master and the attributes that an edit sets ([`CARRIED`]) differs.
pub(crate) fn differ(old: &Shape, new: &Shape) -> bool {
    names_differ(old, new) || attributes_differ(&old.raw, &new.raw)
}

fn names_differ(old: &Shape, new: &Shape) -> bool {
    old.name != new.name || old.name_u != new.name_u || old.master != new.master || old.master_shape != new.master_shape
}

fn attributes_differ(old: &RawAttrs, new: &RawAttrs) -> bool {
    CARRIED.iter().any(|name| old.get(name) != new.get(name))
}

/// Notes what such a change carries, and the name the element's `draw:name` is written with when the person renamed the shape.
pub(crate) fn note(delta: &mut Tier2Delta, old: &Shape, new: &Shape) {
    delta.fields = names_differ(old, new);
    delta.attributes = attributes_differ(&old.raw, &new.raw);
    if old.name != new.name {
        delta.draw_name.clone_from(&new.name);
    }
}

/// What DiaCraft's data says of the names once the element says `written` in its `draw:name`: a name the element says is not said again.
pub(crate) fn said_by_the_element(t: &mut Tier2, written: Option<&str>) {
    let Some(written) = written else { return };
    for name in [&mut t.name, &mut t.name_u] {
        if name.as_deref() == Some(written) {
            *name = None;
        }
    }
}

/// The attributes of the shape ride in the data of a VSDX file that the shape's style holds: the data is made for them when the style holds none, and taken out when they were all it held.
pub(crate) fn follow_attributes(t: &mut Tier2, model: &Shape) {
    let said = t.vsdx.as_deref().map(|shell| &shell.raw);
    if CARRIED.iter().all(|name| said.and_then(|raw| raw.get(name)) == model.raw.get(name)) {
        return;
    }
    let bare = crate::ext::shell::shape_shell(model, &model.kind);
    t.vsdx = match t.vsdx.take() {
        // Deleted-member markers are the data's own members, which the model's shape does not hold.
        Some(held) if bare.is_some() || !held.children.is_empty() => {
            let mut held = Arc::unwrap_or_clone(held);
            held.raw = model.raw.clone();
            Some(Arc::new(held))
        }
        Some(_) => None,
        None => bare.map(Arc::new),
    };
}

/// The native outputs of the file's markup as the save leaves them: a shape whose `draw:name` is written anew has the fingerprint of the new one.
pub(crate) fn natives_under(natives: Option<Natives>, written: Option<&str>) -> Option<Natives> {
    natives.map(|mut n| {
        if written.is_some() {
            n.name = Some(crate::ext::fingerprint::name_fp(written));
        }
        n
    })
}
