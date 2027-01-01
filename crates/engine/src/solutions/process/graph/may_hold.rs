//! Which shapes can hold the rows that a BPMN shape is read by: a shape with a master or Shape Data of its own, and a member of an instance that stands for such a shape of the
//! master. A member has no master of its own: it takes its rows from that shape, so it is looked at before any cell is read.

use std::collections::HashMap;

use diacraft_doc::{Shape, ShapeRef};

use crate::draw::Reader;

/// What has been asked of masters and of their shapes, each once.
#[derive(Default)]
pub(crate) struct MayHold {
    /// By the `ID` of a master, whether some shape of it holds Shape Data or has a master of its own.
    masters: HashMap<u32, bool>,
    /// The entry of `masters` asked for last: the instances of one master mostly follow one another.
    last: Option<(u32, bool)>,
    /// By the `ID` of a master and that of a shape in it, whether a member that stands for that shape can hold the rows.
    known: HashMap<(u32, u32), bool>,
}

impl MayHold {
    /// Whether the shape, which is at `at`, can hold the rows. `above` is what [`MayHold::below`] gave for the list that holds it.
    pub(crate) fn ask(&mut self, reader: &Reader<'_>, shape: &Shape, above: Option<u32>, at: impl FnOnce() -> ShapeRef) -> bool {
        if shape.master.is_some() || has_data(shape) {
            return true;
        }
        let (Some(master), Some(stands_for)) = (above, shape.master_shape) else { return false };
        *self.known.entry((master, stands_for)).or_insert_with(|| stands_for_data(reader, &at()))
    }

    /// The master to ask about for the shapes inside `shape`: the one it names, else `above`. None where no shape of that master can give a member the rows, so that none of
    /// its members is looked up.
    pub(crate) fn below(&mut self, reader: &Reader<'_>, shape: &Shape, above: Option<u32>) -> Option<u32> {
        let Some(master) = shape.master else { return above };
        let holds = match self.last {
            Some((asked, holds)) if asked == master => holds,
            _ => *self.masters.entry(master).or_insert_with(|| holds_data(reader, master)),
        };
        self.last = Some((master, holds));
        holds.then_some(master)
    }
}

/// Whether the shape holds Shape Data of its own.
fn has_data(shape: &Shape) -> bool {
    shape.sheet.sections.iter().any(|section| section.name.as_str() == "Property")
}

/// Whether some shape of the master `master` holds Shape Data or has a master of its own.
fn holds_data(reader: &Reader<'_>, master: u32) -> bool {
    let mut lists: Vec<_> = reader.resolver().master(master).map(|of| &of.shapes).into_iter().collect();
    while let Some(list) = lists.pop() {
        for shape in list.iter() {
            if shape.master.is_some() || has_data(shape) {
                return true;
            }
            lists.push(&shape.children);
        }
    }
    false
}

/// Whether the shape of the master that the member at `at` stands for holds Shape Data, or has a master of its own.
fn stands_for_data(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let step = reader.resolver().master_step(at).ok().flatten();
    step.and_then(|step| reader.resolver().shape(&step.shape)).is_some_and(|of| of.master.is_some() || has_data(of))
}
