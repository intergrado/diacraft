//! The link to a master and the geometry that is the master's (item 6): **both rest on the outline, so an outline another
//! program changed takes them out together**. The geometry goes alone when the master it names is another.

use crate::ext::fingerprint::Key;
use crate::ext::payload::Tier2;

/// Makes a stale item of the master's geometry one with the shape's link to the master, where it has one: the link's key says both.
pub(super) fn join_link(t: &Tier2, stale: &mut Vec<Key>) {
    if !stale.contains(&Key::AsMaster) || (t.master.is_none() && t.master_shape.is_none()) {
        return;
    }
    stale.retain(|key| *key != Key::AsMaster);
    if !stale.contains(&Key::Master) {
        stale.push(Key::Master);
    }
}

/// Takes out the link and the geometry that goes with it, or the geometry alone, as `keys` say.
pub(super) fn take_out(t: &mut Tier2, keys: &[Key]) {
    let link = keys.contains(&Key::Master);
    if link {
        (t.master, t.master_shape) = (None, None);
    }
    if link || keys.contains(&Key::AsMaster) {
        t.as_master = None;
        t.fps.remove(&Key::AsMaster.attr());
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/of_master/tests.rs"]
mod tests;
