//! Which relationships the elements of a page or master part name.

use std::collections::HashSet;

use diacraft_container::xml::Step;
use diacraft_doc::package::Care;
use diacraft_opc::xml::{El, Node};

use crate::ns::{NS_REL, Scope};
use crate::write::R;
use crate::write::trees::part_walk::{PartWalk, text_of};
use crate::write::trees::parts::RelRow;

/// The search of a part for the relationships that its elements name.
struct Naming<'a> {
    /// The ids that are looked for.
    ids: HashSet<&'a str>,
    care: Care,
    found: HashSet<&'a str>,
}

impl Naming<'_> {
    /// Looks at the attributes of `el`, inside which `scope` is the scope.
    fn look_at(&mut self, el: &El, scope: &Scope) {
        for (name, value) in &el.attrs {
            if let Some(id) = self.ids.get(value.as_str()).copied()
                && (self.care == Care::MayBe
                    || name.split_once(':').is_some_and(|(prefix, local)| prefix != "xmlns" && scope.is_attr_in(name, local, NS_REL)))
            {
                self.found.insert(id);
            }
        }
    }

    /// Looks at `el` and at everything in it. `outer` is the scope around it.
    fn look_through(&mut self, el: &El, outer: &Scope) {
        let mut open = vec![(el, outer.clone())];
        while let Some((element, outer)) = open.pop() {
            let scope = outer.enter(element);
            self.look_at(element, &scope);
            open.extend(element.elements().map(|child| (child, scope.clone())));
        }
    }
}

/// The ids of `rows` that an attribute of an element of the part `bytes` has for its value: one in the relationships namespace, or with [`Care::MayBe`] any. A text never names a relationship.
/// The part is read one shape at a time.
pub(super) fn named<'a>(part: &str, bytes: &[u8], rows: &'a [RelRow], care: Care) -> R<HashSet<&'a str>> {
    let mut naming = Naming { ids: rows.iter().map(|row| row.id.as_str()).collect(), care, found: HashSet::new() };
    let text = text_of(part, bytes)?;
    let mut walk = PartWalk::new(part, &text);
    let mut open: Vec<Scope> = Vec::new();
    while let Some((step, _)) = walk.next(|el, depth| depth == 1 || (depth == 2 && (el.is("Shapes") || el.is("Connects"))))? {
        let outer = open.last().cloned().unwrap_or_else(Scope::empty);
        match step {
            Step::Enter(head) => {
                let scope = outer.enter(&head);
                naming.look_at(&head, &scope);
                open.push(scope);
            }
            Step::Whole(Node::El(el)) => naming.look_through(&el, &outer),
            Step::Whole(_) => {}
            Step::Leave => {
                open.pop();
            }
        }
    }
    walk.finish()?;
    Ok(naming.found)
}
