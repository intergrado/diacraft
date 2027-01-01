//! That the shapes of a page follow the `Theme` style through their masters, but for the members of a group that keeps its look.

use diacraft_doc::{CellAddr, Document, Links, Resolver, ShapeRef, SheetRef};

use super::{named, standing, theme_id};

/// Whether the shape at `at` is a member of a group that keeps its look under every theme, as a sign does: the group holds a lock of the theme's colours.
fn keeps_its_look(d: &Document, at: &ShapeRef) -> bool {
    let res = Resolver::new(d);
    (1..at.path.len()).any(|depth| {
        let group = SheetRef::Shape(ShapeRef { owner: at.owner, path: at.path[..depth].to_vec() });
        let lock = res.resolve(&group, &CellAddr::direct("LockThemeColors")).and_then(|found| found.value.cell);
        lock.and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|n| n != 0.0)
    })
}

/// Asserts that each shape of page `page` that stands for a master's shape holds no link of its own, and that the master's shape links the `Theme` style for its three families, or for none where
/// it [`keeps_its_look`].
#[track_caller]
pub(super) fn assert_through_masters(d: &Document, page: u32) {
    let theme = Some(theme_id(d));
    let mut wrong = Vec::new();
    let found = standing(d, page);
    for s in &found {
        if s.own != Links::default() {
            wrong.push(format!("{}: holds links of its own {:?}", named(d, &s.at), s.own));
        }
        let links = [s.theirs.line, s.theirs.fill, s.theirs.text];
        if keeps_its_look(d, &s.at) {
            if links.contains(&theme) {
                wrong.push(format!("{}: a theme reaches a member of a sign: {:?}", named(d, &s.at), s.theirs));
            }
        } else if links != [theme; 3] {
            wrong.push(format!("{}: its master's shape links {:?}, not the Theme style {theme:?}", named(d, &s.at), s.theirs));
        }
    }
    assert!(!found.is_empty(), "page {page} has instances");
    assert!(wrong.is_empty(), "{} of {} shapes of page {page}:\n{}", wrong.len(), found.len(), wrong.join("\n"));
}
