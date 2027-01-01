//! What a drop of a master of several shapes gives: the drop itself, made on a page of its own, so that the rule that sizes and places the members stands in one place.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Owner, Page, ShapeList, ShapeType, SharedVec, SheetRef};

use super::Member;
use crate::draw::{Follow, Reader};
use crate::master_window::bare;
use crate::stencil::drop_own;

/// The `ID` of the page the drop is made on.
const PAGE: u32 = 1;

/// The group a drop of a master makes: its size, and what each member holds, by the `ID` of the master shape it stands for.
pub(in crate::master_window) struct Dropped {
    pub(in crate::master_window) size: [f64; 2],
    pub(super) members: HashMap<u32, Member>,
    /// The members of the group as the drop made them, in the master's order.
    pub(in crate::master_window) children: ShapeList,
}

impl Dropped {
    /// The drop of `master` in the styles and colors of `source`. None for a master that cannot be dropped, and for one whose drop is no group of several members: there is nothing to
    /// follow then, and the instances are left as they are.
    pub(in crate::master_window) fn of(source: &Document, master: &Master) -> Option<Dropped> {
        let mut doc = bare(source);
        doc.masters = SharedVec::from_vec(vec![Arc::new(master.clone())]);
        doc.pages = SharedVec::from_vec(vec![Arc::new(Page::new(PAGE, "Drop"))]);
        // A master the drop refuses in words has no instance that a drop made, so there is nothing to compare with.
        let made = drop_own(&mut doc, PAGE, master.id, (0.0, 0.0), 0, Follow::Never).ok()?;
        let at = doc.find_shape(Owner::Page(PAGE), made.info.id)?;
        let group = doc.shape(&at).filter(|group| group.kind == ShapeType::Group)?;
        let members: HashMap<u32, Member> =
            group.children.iter().filter(|c| !c.del).filter_map(|c| Some((c.master_shape?, Member::of(c, group.id)))).collect();
        if members.len() < 2 {
            return None;
        }
        let reader = Reader::new(&doc);
        let sheet = SheetRef::Shape(at);
        let size = [reader.number(&sheet, "Width"), reader.number(&sheet, "Height")];
        Some(Dropped { size, members, children: group.children.clone() })
    }
}
