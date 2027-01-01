//! **A group that another program wrote with no name, or with a name another group of the page has, takes a layer and is saved into the file**: the file finds the
//! data of a group by its `draw:name`, so the save names the group that needs an entry, and only that one.

use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_clean, save};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing, part_bytes, part_of, rect};

/// One group of a random page: its name (empty for none), its two rectangles or a group and a rectangle.
struct Tree {
    text: String,
    /// The first rectangle of each group, in the order of the groups.
    first: Vec<String>,
    /// The number of rectangles made.
    count: u32,
}

/// A rectangle by its name, `x` centimetres from the left on the row `y`.
pub(super) fn member(name: &str, x: f64, y: f64) -> String {
    rect(name, (x, y, 2.0, 2.0), "")
}

/// A `draw:g` of the shapes, with a `draw:name` or with none.
pub(super) fn group(name: &str, inner: &str) -> String {
    if name.is_empty() { format!("<draw:g>{inner}</draw:g>") } else { format!("<draw:g draw:name=\"{name}\">{inner}</draw:g>") }
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// Every group of the first page, a group before its members: the name of its first rectangle, its `ID`, its name and the names of its layers, sorted.
fn held(s: &mut Session) -> Vec<(String, u64, String, Vec<String>)> {
    let page = first_page(s);
    let listed = run(s, "layer.list", json!({ "page": page }));
    let names: Vec<(String, String)> =
        listed["layers"].as_array().unwrap().iter().map(|layer| (layer["id"].to_string(), layer["name"].as_str().unwrap().to_owned())).collect();
    let doc = s.document().unwrap();
    let mut out = Vec::new();
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        if shape.children.is_empty() {
            continue;
        }
        let mut first = shape.children.get(0).unwrap();
        while let Some(inner) = first.children.get(0) {
            first = inner;
        }
        let members = shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
        let mut layers: Vec<String> = members
            .split(';')
            .filter(|id| !id.is_empty())
            .map(|id| names.iter().find(|(n, _)| n == id).map_or_else(|| format!("layer {id}"), |(_, name)| name.clone()))
            .collect();
        layers.sort();
        let name = shape.name_u.as_deref().unwrap_or_default().to_owned();
        out.push((first.name.as_deref().unwrap_or_default().to_owned(), u64::from(shape.id), name, layers));
        stack.extend(shape.children.iter().rev());
    }
    out
}

/// The names of the layers and the name of each group by its first rectangle.
fn by_member(s: &mut Session) -> Vec<(String, String, Vec<String>)> {
    held(s).into_iter().map(|(member, _, name, layers)| (member, name, layers)).collect()
}

/// The `ID` of the group whose first rectangle is `first`.
pub(super) fn group_of(s: &mut Session, first: &str) -> u64 {
    held(s).into_iter().find(|(member, ..)| member == first).unwrap_or_else(|| panic!("no group of {first}")).1
}

/// Puts the group on the layer `layer` alone, adding the layer when the page has none of that name.
fn put_on(s: &mut Session, group: u64, layer: &str) {
    let page = first_page(s);
    let listed = run(s, "layer.list", json!({ "page": page }));
    if !listed["layers"].as_array().unwrap().iter().any(|l| l["name"] == layer) {
        run(s, "layer.add", json!({ "name": layer, "page": page }));
    }
    run(s, "layer.assign", json!({ "ids": [group], "layers": [layer], "page": page }));
}

/// `content` with the name `name` written on the `nth` (from 0) `draw:g` that has none.
fn named_at(content: &str, nth: usize, name: &str) -> String {
    let at = content.match_indices("<draw:g>").nth(nth).unwrap_or_else(|| panic!("no group {nth} with no name in {content}")).0;
    format!("{}<draw:g draw:name=\"{name}\">{}", &content[..at], &content[at + "<draw:g>".len()..])
}

/// The `name` and `given` of each `group` entry of DiaCraft's document file, in its order.
pub(super) fn entries(bytes: &[u8]) -> Vec<(String, Option<String>)> {
    let file = part_of(bytes, "DiaCraft/document.xml");
    let attr = |tag: &str, name: &str| tag.split_once(&format!(" {name}=\"")).map(|(_, rest)| rest.split('"').next().unwrap().to_owned());
    file.split("<diacraft:group ")
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
        .map(|tag| (attr(tag, "name").unwrap(), attr(tag, "given")))
        .collect()
}

fn row(member: &str, name: &str, layers: &[&str]) -> (String, String, Vec<String>) {
    (member.to_owned(), name.to_owned(), layers.iter().map(|l| (*l).to_owned()).collect())
}

/// Saves into the file a second time: nothing was edited, and the file keeps its bytes.
#[track_caller]
fn saves_again_as_no_edit(s: &mut Session, dir: &Dir) {
    let bytes = dir.read("a.odg");
    let again = save(s);
    assert_eq!(again["edited"], false, "{again}");
    assert_eq!(dir.read("a.odg"), bytes);
}

/// A group of two rectangles beside a third rectangle.
pub(super) fn one_group() -> Drawing {
    Drawing::new().page(&format!("{}{}", group("", &format!("{}{}", member("a", 2.0, 3.0), member("b", 5.0, 3.0))), member("c", 9.0, 3.0)))
}

#[test]
fn a_group_with_no_name_takes_a_layer_and_is_saved_into_the_file_under_a_name_of_its_own() {
    let dir = Dir::new();
    let drawing = one_group();
    let mut s = open_drawing(&dir, &drawing);
    let g = group_of(&mut s, "a");
    put_on(&mut s, g, "Mine");
    save(&mut s);
    // Only the start tag of the group changed.
    assert_eq!(content_of(&dir.read("a.odg")), named_at(&drawing.content_xml(), 0, &format!("Group_{g}")));
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(by_member(&mut back), [row("a", &format!("Group_{g}"), &["Mine"])]);
    saves_again_as_no_edit(&mut s, &dir);
    // A second edit, in the session that saved: the group keeps the name, and its layer.
    let c = crate::support::odg_build::id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.5, "dy": 0.0 }));
    put_on(&mut s, g, "Yours");
    save(&mut s);
    assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", &format!("Group_{g}"), &["Yours"])]);
    // And in the session that opened the file.
    put_on(&mut back, g, "Theirs");
    let saved = run(&mut back, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert_clean(&saved, "a save of the file read again");
    assert_eq!(by_member(&mut opened(&dir.path("b.odg"))), [row("a", &format!("Group_{g}"), &["Theirs"])]);
}

#[test]
fn the_group_that_takes_a_layer_is_named_and_the_others_keep_their_bytes() {
    let dir = Dir::new();
    let inner = format!("{}{}", member("c", 2.0, 8.0), member("d", 5.0, 8.0));
    let drawing = Drawing::new().page(&format!(
        "{}{}",
        group("", &format!("{}{}", member("a", 2.0, 3.0), member("b", 5.0, 3.0))),
        group("", &format!("{}{}", group("", &inner), member("e", 9.0, 8.0)))
    ));
    let mut s = open_drawing(&dir, &drawing);
    let (first, outer, inner) = (group_of(&mut s, "a"), group_of(&mut s, "c"), held(&mut s)[2].1);
    assert_ne!(outer, inner);
    put_on(&mut s, inner, "One");
    save(&mut s);
    let content = drawing.content_xml();
    assert_eq!(content_of(&dir.read("a.odg")), named_at(&content, 2, &format!("Group_{inner}")));
    assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", "", &[]), row("c", "", &[]), row("c", &format!("Group_{inner}"), &["One"])]);
    // The first group and the one round the inner group take a layer too.
    put_on(&mut s, first, "Two");
    put_on(&mut s, outer, "Three");
    save(&mut s);
    let all = named_at(&named_at(&named_at(&content, 2, &format!("Group_{inner}")), 1, &format!("Group_{outer}")), 0, &format!("Group_{first}"));
    assert_eq!(content_of(&dir.read("a.odg")), all);
    assert_eq!(
        by_member(&mut opened(&dir.path("a.odg"))),
        [
            row("a", &format!("Group_{first}"), &["Two"]),
            row("c", &format!("Group_{outer}"), &["Three"]),
            row("c", &format!("Group_{inner}"), &["One"]),
        ]
    );
    saves_again_as_no_edit(&mut s, &dir);
}

/// Two groups of the name `Tray`, the first of `a` and `b` and the second of `c` and `d`.
pub(super) fn two_trays() -> Drawing {
    let of = |x: &str, y: &str, row: f64| group("Tray", &format!("{}{}", member(x, 2.0, row), member(y, 5.0, row)));
    Drawing::new().page(&format!("{}{}", of("a", "b", 3.0), of("c", "d", 8.0)))
}

#[test]
fn of_two_groups_of_one_name_the_one_that_takes_a_layer_is_renamed_and_read_back_by_its_name() {
    // Each of the two alone.
    for (on, nth) in [("a", 0), ("c", 1)] {
        let dir = Dir::new();
        let drawing = two_trays();
        let mut s = open_drawing(&dir, &drawing);
        let g = group_of(&mut s, on);
        put_on(&mut s, g, "Mine");
        save(&mut s);
        let content = drawing.content_xml();
        let at = content.match_indices("draw:name=\"Tray\"").nth(nth).unwrap().0;
        let expected = format!("{}draw:name=\"Tray_{g}\"{}", &content[..at], &content[at + "draw:name=\"Tray\"".len()..]);
        assert_eq!(content_of(&dir.read("a.odg")), expected, "{on}");
        assert_eq!(entries(&dir.read("a.odg")), [(format!("Tray_{g}"), Some("Tray".to_owned()))], "{on}");
        let mine = |m: &str| if m == on { vec!["Mine"] } else { Vec::new() };
        assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", "Tray", &mine("a")), row("c", "Tray", &mine("c"))], "{on}");
        saves_again_as_no_edit(&mut s, &dir);
        // Then the other one: it is the only group of the name left, and keeps its element.
        let other = if on == "a" { "c" } else { "a" };
        let h = group_of(&mut s, other);
        put_on(&mut s, h, "Yours");
        save(&mut s);
        assert_eq!(content_of(&dir.read("a.odg")), expected, "{on}: the other group keeps its element");
        let layers = |m: &str| if m == on { vec!["Mine"] } else { vec!["Yours"] };
        assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", "Tray", &layers("a")), row("c", "Tray", &layers("c"))], "{on}");
    }
}

#[test]
fn of_two_groups_of_one_name_that_both_take_a_layer_one_keeps_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &two_trays());
    let (a, c) = (group_of(&mut s, "a"), group_of(&mut s, "c"));
    put_on(&mut s, a, "Mine");
    put_on(&mut s, c, "Yours");
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("<draw:g draw:name=\"Tray\">") && content.contains(&format!("<draw:g draw:name=\"Tray_{c}\">")), "{content}");
    assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", "Tray", &["Mine"]), row("c", "Tray", &["Yours"])]);
    saves_again_as_no_edit(&mut s, &dir);
}

#[test]
fn a_copy_and_a_paste_of_a_group_with_no_name_on_a_layer_are_saved_and_the_group_deleted_again() {
    for how in ["duplicate", "paste"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &one_group());
        let g = group_of(&mut s, "a");
        let page = first_page(&s);
        put_on(&mut s, g, "Mine");
        let copy = if how == "duplicate" {
            run(&mut s, "shape.duplicate", json!({ "ids": [g], "page": page, "dx": 0.0, "dy": -2.0 }))["ids"][0].clone()
        } else {
            run(&mut s, "edit.copy", json!({ "ids": [g], "page": page }));
            run(&mut s, "edit.paste", json!({ "page": page }))["ids"][0].clone()
        };
        save(&mut s);
        let mut back = opened(&dir.path("a.odg"));
        let found = held(&mut back);
        assert_eq!(found.len(), 2, "{how}");
        assert!(found.iter().all(|(_, _, name, layers)| !name.is_empty() && layers == &["Mine"]), "{how}: {found:?}");
        run(&mut s, "shape.delete", json!({ "ids": [g, copy], "page": page }));
        save(&mut s);
        assert_eq!(held(&mut opened(&dir.path("a.odg"))).len(), 0, "{how}");
    }
}

/// A group with no layer stays with no name when a group beside it, with no name either, takes one and a copy of the first is pasted.
#[test]
fn a_paste_of_a_group_with_no_name_beside_one_with_a_layer_is_saved() {
    let dir = Dir::new();
    let two = |x: &str, y: &str, row: f64| group("", &format!("{}{}", member(x, 2.0, row), member(y, 5.0, row)));
    let drawing = Drawing::new().page(&format!("{}{}", two("a", "b", 3.0), two("c", "d", 8.0)));
    let mut s = open_drawing(&dir, &drawing);
    let (a, c) = (group_of(&mut s, "a"), group_of(&mut s, "c"));
    let page = first_page(&s);
    put_on(&mut s, c, "Mine");
    run(&mut s, "edit.copy", json!({ "ids": [a], "page": page }));
    run(&mut s, "edit.paste", json!({ "page": page }));
    save(&mut s);
    let found = by_member(&mut opened(&dir.path("a.odg")));
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[0], row("a", "", &[]));
    assert_eq!(found[1], row("c", &format!("Group_{c}"), &["Mine"]));
}

#[test]
fn a_save_after_the_layer_is_undone_takes_the_name_away_and_redo_gives_it_again() {
    let dir = Dir::new();
    let drawing = one_group();
    let mut s = open_drawing(&dir, &drawing);
    let g = group_of(&mut s, "a");
    put_on(&mut s, g, "Mine");
    save(&mut s);
    let named = content_of(&dir.read("a.odg"));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(content_of(&dir.read("a.odg")), drawing.content_xml(), "the group is as it was, with no name");
    assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", "", &[])]);
    run(&mut s, "edit.redo", json!({}));
    save(&mut s);
    assert_eq!(content_of(&dir.read("a.odg")), named);
    assert_eq!(by_member(&mut opened(&dir.path("a.odg"))), [row("a", &format!("Group_{g}"), &["Mine"])]);
}

/// **A group of the file that needs no entry is not touched** by a save that names another, or by a save after it moved or a member of it took a connector.
#[test]
fn a_group_that_needs_no_entry_keeps_no_name() {
    let titled = format!("<draw:g><svg:title>Pair</svg:title>{}{}</draw:g>", member("a", 2.0, 3.0), member("b", 5.0, 3.0));
    let other = group("", &format!("{}{}", member("c", 2.0, 8.0), member("d", 5.0, 8.0)));
    let drawing = Drawing::new().page(&format!("{titled}{other}{}", member("e", 12.0, 3.0)));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let (a, c) = (group_of(&mut s, "a"), group_of(&mut s, "c"));
    let page = first_page(&s);
    let e = crate::support::odg_build::id_of(s.document().unwrap(), 0, "e");
    run(&mut s, "shape.move", json!({ "ids": [a, c], "dx": 0.5, "dy": 0.0 }));
    // The connector goes to the rectangle `c`, which the reader numbers right after its group.
    run(&mut s, "connector.add", json!({ "page": page, "from": { "id": e }, "to": { "id": c + 1 } }));
    run(&mut s, "shape.duplicate", json!({ "ids": [e], "page": page, "dx": 0.0, "dy": -2.0 }));
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches("<draw:g>").count(), 2, "{content}");
    assert_eq!(content.matches("<draw:g draw:name").count(), 0, "{content}");
    assert!(part_bytes(&dir.read("a.odg"), "DiaCraft/document.xml").is_none_or(|d| !String::from_utf8(d).unwrap().contains("Group_")));
}

fn pick(seed: &mut u64, below: u64) -> u64 {
    *seed = diacraft_doc::splitmix64(*seed);
    *seed % below
}

/// A group to `depth`, named by the pick: none, `Tray` or `Box`, of a rectangle and a group or another rectangle.
fn random_group(tree: &mut Tree, seed: &mut u64, depth: u64) {
    let name = ["", "", "Tray", "Box"][usize::try_from(pick(seed, 4)).unwrap()];
    let open = if name.is_empty() { "<draw:g>".to_owned() } else { format!("<draw:g draw:name=\"{name}\">") };
    tree.text.push_str(&open);
    let slot = tree.first.len();
    tree.first.push(String::new());
    let next = |tree: &mut Tree| {
        let n = tree.count;
        tree.count += 1;
        let (column, line) = (f64::from(n % 6), f64::from(n / 6));
        tree.text.push_str(&member(&format!("s{n}"), 1.0 + 3.0 * column, 1.0 + 3.0 * line));
        format!("s{n}")
    };
    if depth > 0 && pick(seed, 2) == 0 {
        let inner = tree.first.len();
        random_group(tree, seed, depth - 1);
        tree.first[slot] = tree.first[inner].clone();
        next(tree);
    } else {
        tree.first[slot] = next(tree);
        next(tree);
    }
    tree.text.push_str("</draw:g>");
}

/// **Every group reads back on its own layer and no other**, whatever its name, the names of the others and the groups inside and round it.
#[test]
fn any_groups_of_a_page_that_take_layers_read_back_each_on_its_own() {
    for seed in 0..24_u64 {
        let mut state = seed.wrapping_mul(0x5851_F42D_4C95_7F2D);
        let mut tree = Tree { text: String::new(), first: Vec::new(), count: 0 };
        for _ in 0..1 + pick(&mut state, 3) {
            random_group(&mut tree, &mut state, 2);
        }
        let drawing = Drawing::new().page(&tree.text);
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing);
        let before = held(&mut s);
        let mut chosen: Vec<usize> = (0..1 + pick(&mut state, 3)).map(|_| usize::try_from(pick(&mut state, before.len() as u64)).unwrap()).collect();
        chosen.sort_unstable();
        chosen.dedup();
        for (n, at) in chosen.iter().enumerate() {
            put_on(&mut s, before[*at].1, &format!("L{n}"));
        }
        let expected = held(&mut s);
        let saved = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("seed {seed}: {e}\n{}", tree.text));
        assert_clean(&saved, &format!("seed {seed}: {}", tree.text));
        let back = held(&mut opened(&dir.path("a.odg")));
        let of = |groups: &[(String, u64, String, Vec<String>)]| {
            groups.iter().map(|(m, id, _, layers)| (m.clone(), *id, layers.clone())).collect::<Vec<_>>()
        };
        assert_eq!(of(&back), of(&expected), "seed {seed}: {}", content_of(&dir.read("a.odg")));
        // A group that had a name has it again.
        for (now, was) in back.iter().zip(&before) {
            if !was.2.is_empty() {
                assert_eq!(now.2, was.2, "seed {seed}: {}", content_of(&dir.read("a.odg")));
            }
        }
    }
}
