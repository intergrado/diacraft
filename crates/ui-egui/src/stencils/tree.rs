//! The folders of More Shapes as the window reads them (`stencil.list`'s `category_path`, the engine's `stencil/tree.rs`) and the tree it makes of them.
//!
//! **The window knows no folder and no stencil by name**: a folder is its id, and its name is what the row says. The tree is made of the stencils the list names, open and available, **from
//! the stencils alone**: no master is read, listed or made (a test counts it over six thousand). A folder with no stencil that has a master to see is not made, so none is empty. A stencil that
//! names no folder (a list a test or another app gave) is listed on its own, as it was before.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{AvailableStencil, StencilInfo, text};

/// The most folders a stencil stands under (the engine's own limit): a longer path is cut there.
pub const MAX_DEPTH: usize = diacraft_engine::stencil::MAX_FOLDER_DEPTH;
/// The most other paths of one stencil the menu files it under.
pub const MAX_ALSO: usize = 8;

/// One folder of a stencil's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRef {
    /// A stable id: what a folder is, whatever its name says.
    pub id: String,
    pub name: String,
    /// Stands after the folders beside it, which are in alphabetical order.
    pub last: bool,
}

/// The folders of an entry of the list, from the category down: its `category_path`, at most [`MAX_DEPTH`] folders and only up to the first that has no id or no name; and for a list that
/// names none, its `category` as one folder (the list as it was before the folders).
pub fn path_of(entry: &Value) -> Vec<FolderRef> {
    let mut path = entry.get("category_path").and_then(Value::as_array).map(|folders| folders_of(folders)).unwrap_or_default();
    if path.is_empty()
        && let Some(category) = text(entry, "category")
    {
        path.push(FolderRef { id: category.clone(), name: category, last: false });
    }
    path
}

/// The folders of `folders`, from the category down: at most [`MAX_DEPTH`] folders and only up to the first that has no id or no name.
fn folders_of(folders: &[Value]) -> Vec<FolderRef> {
    let mut path = Vec::new();
    for folder in folders.iter().take(MAX_DEPTH) {
        let (Some(id), Some(name)) = (text(folder, "id"), text(folder, "name")) else { break };
        path.push(FolderRef { id, name, last: folder.get("last").and_then(Value::as_bool) == Some(true) });
    }
    path
}

/// The paths of the folders an entry of the list stands in besides `category_path` (`also_paths`), each read as [`path_of`] reads one, at most [`MAX_ALSO`] of them; a
/// path with no folder to name is left out.
pub fn also_of(entry: &Value) -> Vec<Vec<FolderRef>> {
    let Some(paths) = entry.get("also_paths").and_then(Value::as_array) else { return Vec::new() };
    paths.iter().take(MAX_ALSO).map(|path| path.as_array().map(|folders| folders_of(folders)).unwrap_or_default()).filter(|p| !p.is_empty()).collect()
}

/// A stencil the menu offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offered<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub open: bool,
}

/// A folder of the tree: the folders inside it (in alphabetical order, the ones that stand last after them) and then its stencils (the open ones first, each in the engine's order).
#[derive(Debug, PartialEq, Eq)]
pub struct Folder<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub folders: Vec<Folder<'a>>,
    pub stencils: Vec<Offered<'a>>,
    /// A stencil is open in this folder or any of its descendants.
    pub has_open: bool,
}

/// What More Shapes lists: the categories, and the stencils of a list that names no folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tree<'a> {
    pub categories: Vec<Folder<'a>>,
    pub unfiled: Vec<Offered<'a>>,
}

#[derive(Default)]
struct Making<'a> {
    name: &'a str,
    last: bool,
    folders: BTreeMap<&'a str, Making<'a>>,
    stencils: Vec<Offered<'a>>,
}

impl<'a> Making<'a> {
    /// The folders of `folders`, sorted: alphabetically by name, the ones that stand last after the rest, and by id where two names are the same.
    fn sorted(folders: BTreeMap<&'a str, Making<'a>>) -> Vec<Folder<'a>> {
        let mut sorted: Vec<(&'a str, Making<'a>)> = folders.into_iter().collect();
        sorted.sort_by_cached_key(|(id, making)| (making.last, making.name.to_lowercase(), *id));
        sorted
            .into_iter()
            .map(|(id, making)| {
                let folders = Making::sorted(making.folders);
                let has_open = making.stencils.iter().any(|stencil| stencil.open) || folders.iter().any(|folder| folder.has_open);
                Folder { id, name: making.name, folders, stencils: making.stencils, has_open }
            })
            .collect()
    }
}

/// Whether two paths lead to the same folder: the same ids in order.
fn same_folders(a: &[FolderRef], b: &[FolderRef]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.id == b.id)
}

/// Files `offered` under `path`, making the folders it needs; the first name a folder is given is its name.
fn file<'a>(root: &mut Making<'a>, path: &'a [FolderRef], offered: Offered<'a>) {
    let mut here = root;
    for folder in path.iter().take(MAX_DEPTH) {
        here = here.folders.entry(folder.id.as_str()).or_insert_with(|| Making { name: &folder.name, last: folder.last, ..Making::default() });
    }
    here.stencils.push(offered);
}

/// The tree of the built-in stencils: the open ones first, then the available ones, each in the engine's order. A stencil is read once (the first entry of its id), and listed in each of its
/// folders once (its `category_path` and its `also_paths`): the same stencil by any of them. One with no master to see is in no folder, and so makes none; one with no path stays in
/// [`Tree::unfiled`].
pub fn build<'a>(stencils: &'a [StencilInfo], available: &'a [AvailableStencil]) -> Tree<'a> {
    let open = stencils.iter().filter(|s| s.builtin && !s.is_gathered()).map(|s| {
        let offered = Offered { id: &s.id, name: &s.name, open: true };
        (offered, s.folders.as_slice(), s.also.as_slice(), !s.masters.is_empty())
    });
    let closed = available.iter().map(|a| {
        let offered = Offered { id: &a.id, name: &a.name, open: false };
        (offered, a.folders.as_slice(), a.also.as_slice(), a.masters > 0)
    });
    let mut root = Making::default();
    let mut unfiled = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (offered, path, also, to_see) in open.chain(closed) {
        if !seen.insert(offered.id) {
            continue;
        }
        if path.is_empty() {
            unfiled.push(offered);
        } else if to_see {
            // The folders it stands in, each once: a path named twice lists it once.
            let mut filed: Vec<&[FolderRef]> = vec![path];
            file(&mut root, path, offered);
            for other in also {
                if !filed.iter().any(|seen| same_folders(seen, other)) {
                    filed.push(other);
                    file(&mut root, other, offered);
                }
            }
        }
    }
    Tree { categories: Making::sorted(root.folders), unfiled }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use serde_json::json;

    use super::*;
    use crate::stencils::{parse, parse_available};

    fn ids(folders: &[Folder<'_>]) -> Vec<String> {
        folders.iter().map(|f| f.id.to_owned()).collect()
    }

    fn open(id: &str, path: Value) -> Value {
        json!({"id": id, "name": id.to_uppercase(), "builtin": true, "category_path": path, "masters": [{"id": "m", "name": "M"}]})
    }

    fn closed(id: &str, path: Value, masters: u32) -> Value {
        json!({"id": id, "name": id.to_uppercase(), "category_path": path, "masters_total": masters})
    }

    #[test]
    fn folders_are_alphabetical_with_the_last_ones_after_and_stencils_open_first() {
        let list = json!({
            "stencils": [
                open("open", json!([{"id": "g", "name": "General"}])),
                {"id": "file-1", "name": "Mine", "builtin": false, "masters": [{"id": "1", "name": "Box"}]}
            ],
            "available": [
                closed("z", json!([{"id": "x", "name": "Aids", "last": true}]), 1),
                closed("later", json!([{"id": "g", "name": "General"}]), 1),
                closed("net", json!([{"id": "n", "name": "network"}]), 1),
                closed("biz", json!([{"id": "b", "name": "Business"}, {"id": "c", "name": "Charts"}]), 1)
            ]
        });
        let (mut stencils, available) = (parse(&list), parse_available(&list));
        // A gathering of the window's own is in no folder and no list, whatever it says.
        let mut gathered = stencils[0].clone();
        gathered.kind = crate::stencils::Kind::Quick;
        gathered.id = "quick".to_owned();
        stencils.push(gathered);
        let tree = build(&stencils, &available);
        assert_eq!(ids(&tree.categories), ["b", "g", "n", "x"], "by name, letter case aside, with the last one last");
        assert!(tree.unfiled.is_empty(), "a stencil file is in no folder and no list");
        let general = &tree.categories[1];
        let got: Vec<(&str, bool)> = general.stencils.iter().map(|s| (s.id, s.open)).collect();
        assert_eq!(got, [("open", true), ("later", false)]);
        assert_eq!(ids(&tree.categories[0].folders), ["c"]);
        assert!(tree.categories[0].stencils.is_empty());
    }

    #[test]
    fn nothing_to_see_makes_no_folder_and_an_id_is_listed_once() {
        let list = json!({
            "stencils": [
                {"id": "blank", "name": "Blank", "builtin": true, "category_path": [{"id": "b", "name": "B"}], "masters": []},
                open("twice", json!([{"id": "t", "name": "T"}]))
            ],
            "available": [
                closed("empty", json!([{"id": "e", "name": "E"}]), 0),
                closed("twice", json!([{"id": "u", "name": "U"}]), 1)
            ]
        });
        let (stencils, available) = (parse(&list), parse_available(&list));
        let tree = build(&stencils, &available);
        assert_eq!(ids(&tree.categories), ["t"]);
    }

    #[test]
    fn a_list_with_no_folder_stays_a_plain_list_and_a_category_alone_is_one_folder() {
        let list = json!({"stencils": [
            {"id": "plain", "name": "Plain", "builtin": true, "masters": []},
            {"id": "old", "name": "Old", "builtin": true, "category": "Flowchart", "masters": [{"id": "m", "name": "M"}]}
        ]});
        let (stencils, available) = (parse(&list), parse_available(&list));
        let tree = build(&stencils, &available);
        assert_eq!(tree.unfiled.iter().map(|o| o.id).collect::<Vec<_>>(), ["plain"]);
        assert_eq!(ids(&tree.categories), ["Flowchart"]);
    }

    #[test]
    fn a_path_is_cut_at_the_depth_limit_and_at_a_folder_that_is_not_one() {
        let long: Vec<Value> = (0..40).map(|i| json!({"id": format!("d{i}"), "name": format!("D{i}")})).collect();
        assert_eq!(path_of(&json!({"category_path": long})).len(), MAX_DEPTH);
        let broken = json!({"category": "Cat", "category_path": [{"id": "a", "name": "A"}, {"id": "", "name": "no id"}, {"id": "c", "name": "C"}]});
        assert_eq!(path_of(&broken).iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["a"]);
        // Nothing usable in the path: the category alone.
        assert_eq!(path_of(&json!({"category": "Cat", "category_path": [3, null]})).iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Cat"]);
        assert_eq!(path_of(&json!({"category_path": "not a list"})), []);
        // A name keeps no control character and no more than the window's name length.
        let long_name = "x".repeat(500);
        let path = path_of(&json!({"category_path": [{"id": "a\u{1b}", "name": long_name}]}));
        assert_eq!((path[0].id.as_str(), path[0].name.len()), ("a", 64));
    }

    #[test]
    fn an_also_path_is_cut_at_the_depth_limit() {
        let long: Vec<Value> = (0..40).map(|i| json!({"id": format!("d{i}"), "name": format!("D{i}")})).collect();
        let paths = also_of(&json!({"also_paths": [long]}));
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].len(), MAX_DEPTH);
    }
}
