//! **DiaCraft's own prefix where nothing declares it.** 0.2.8 wrote files in which a comment stands under `diacraft:` and no element round it declares the prefix. No program but DiaCraft writes that
//! prefix, so it is read as DiaCraft writes it: as if the root of the part declared it. Any other prefix that nothing declares names nothing, and one bound to another namespace names that.

use diacraft_container::xml::{El, Node};

use crate::ext::names::{PREFIX, URN};
use crate::read::Reader;

impl Reader<'_> {
    /// Takes the tree of the part `name`, just parsed, as the one that is read: a part that lacks the declaration of DiaCraft's prefix is given it on its root and noted
    /// ([`ReadReport::undeclared`](crate::ReadReport)), so that all that is read, kept or charged of it is what it is of a part that has the declaration.
    pub(in crate::read) fn takes_part(&mut self, name: &str, tree: &mut El) {
        if lacks_declaration(tree) {
            tree.attrs.push((format!("xmlns:{PREFIX}"), URN.to_owned()));
            self.report.undeclared.push(name.to_owned());
        }
        self.holds_part(tree);
    }
}

/// Whether a name of an element or an attribute in `root` stands under DiaCraft's prefix with no declaration of it in force. An element that declares the prefix, for whatever namespace, binds it for all
/// that is in it, which is not looked at. The walk holds one place for each open element, so no tree makes it recurse.
pub(crate) fn lacks_declaration(root: &El) -> bool {
    let mut open: Vec<std::slice::Iter<'_, Node>> = Vec::new();
    let mut entered = Some(root);
    loop {
        if let Some(el) = entered.take()
            && !el.attrs.iter().any(|(name, _)| name.strip_prefix("xmlns:") == Some(PREFIX))
        {
            if is_ours(&el.name) || el.attrs.iter().any(|(name, _)| is_ours(name)) {
                return true;
            }
            open.push(el.children.iter());
        }
        let Some(inside) = open.last_mut() else { return false };
        match inside.next() {
            Some(Node::El(child)) => entered = Some(child),
            Some(_) => {}
            None => {
                open.pop();
            }
        }
    }
}

/// Whether a name as written stands under DiaCraft's prefix, spelled as DiaCraft writes it.
fn is_ours(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|rest| rest.starts_with(':'))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/values/names/own_prefix/tests.rs"]
mod tests;
