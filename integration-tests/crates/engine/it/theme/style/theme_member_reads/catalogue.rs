//! No built-in master has members that read the look of a group which follows no theme. Every master of every stencil is dropped, in lots, and each theme is put on the page: a member
//! with the theme's fill beside a line that is black by its group is the fault this looks for.

use diacraft_doc::{Document, Links, Shape};
use diacraft_engine::stencil::stencils;
use diacraft_engine::theme::theme_style_id;
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::super::theme_master_links::swept;
use super::{BLACK, apply, members, shape, shown};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, check_session, run};

/// The masters dropped on one page.
const LOT: usize = 40;

/// The cells of a look that members read of their group, by the family of the group's style that gives them.
const READ: [(&str, &[&str]); 3] = [
    ("line", &["LineColor", "LineWeight", "LinePattern", "LineCap"]),
    ("fill", &["FillForegnd", "FillBkgnd", "FillPattern", "ShdwForegnd", "ShdwPattern"]),
    ("words", &["Char.Color", "Char.Font"]),
];

/// Whether `formula` reads the cell `cell` of the shape `id`.
fn reads(formula: &str, id: u32, cell: &str) -> bool {
    let read = format!("Sheet.{id}!{cell}");
    formula.match_indices(&read).any(|(at, _)| !formula[at + read.len()..].starts_with(|next: char| next.is_ascii_alphanumeric()))
}

/// Whether the group leaves the cell `cell` of a member that reads it to a theme: it holds none itself, and it is no sign that keeps its look by a lock.
fn leaves_to_a_theme(group: &Shape, cell: &str) -> bool {
    group.sheet.cell(cell).is_none() && group.sheet.cell("LockThemeColors").is_none()
}

/// The shapes of a master with the groups round each.
fn with_groups(tops: impl Iterator<Item = Shape>) -> Vec<(Shape, Vec<Shape>)> {
    let mut found = Vec::new();
    let mut work: Vec<(Shape, Vec<Shape>)> = tops.map(|top| (top, Vec::new())).collect();
    while let Some((shape, groups)) = work.pop() {
        let inside: Vec<Shape> = groups.iter().cloned().chain([shape.clone()]).collect();
        work.extend(shape.children.iter().map(|child| ((**child).clone(), inside.clone())));
        found.push((shape, groups));
    }
    found
}

/// The members of the masters of `d` that read a cell which their group leaves to a theme and has from none.
fn left_out(d: &Document) -> Vec<String> {
    let theme = theme_style_id(d);
    let mut left = Vec::new();
    for master in &d.masters {
        for (member, groups) in with_groups(master.shapes.iter().map(|top| (**top).clone())) {
            for formula in member.sheet.cells.values().filter_map(|cell| cell.formula.text()) {
                for group in &groups {
                    let Links { line, fill, text } = group.sheet.links;
                    for ((family, cells), link) in READ.iter().zip([line, fill, text]) {
                        let unthemed = |cell: &&&str| reads(formula, group.id, cell) && leaves_to_a_theme(group, cell) && link != theme;
                        left.extend(cells.iter().find(unthemed).map(|cell| {
                            format!("{}: member {} reads {cell} of group {}, whose {family} links {link:?}", named(master), member.id, group.id)
                        }));
                    }
                }
            }
        }
    }
    left
}

fn named(master: &diacraft_doc::Master) -> &str {
    master.name_u.as_deref().unwrap_or("a master with no name")
}

fn no_member_reads_a_group_that_follows_no_theme(part: Part) {
    let masters = stencils().iter().flat_map(|stencil| stencil.masters().iter().filter(|m| swept(m)).map(move |master| (stencil.id, master.id)));
    let masters: Vec<(&str, &str)> = part.of(masters).collect();
    let (mut left, mut readers) = (Vec::new(), 0_usize);
    for lot in masters.chunks(LOT) {
        let mut s = blank_session();
        let dropped: Vec<u32> = lot
            .iter()
            .map(|(stencil, master)| id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 5.0, "y": 4.0}))))
            .collect();
        for theme in ["fernwood", "cinderglow", "inkstone", "plumline", "tidepool"] {
            apply(&mut s, theme);
            left.extend(left_out(doc(&s)).into_iter().map(|what| format!("{theme}: {what}")));
        }
        // What is drawn under the last: no member has a black line by its group.
        for ((_, master), id) in lot.iter().zip(dropped) {
            for member in members(&s, id) {
                if !has_its_groups_line(&s, id, member) {
                    continue;
                }
                readers += 1;
                if shown(&mut s, member, "line") == json!(BLACK) {
                    left.push(format!("{master}: member {member} is drawn with a black line"));
                }
            }
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    assert!(readers > 0, "members of {} masters read the line of their group", masters.len());
    assert!(left.is_empty(), "{} of {} masters:\n{}", left.len(), masters.len(), left.join("\n"));
}

diacraft_testkit_base::in_parts!(
    no_member_reads_a_group_that_follows_no_theme: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8, part_9, part_10, part_11, part_12
);

/// Whether the member `member` of the instance `id` has the line color of a group of its master, one that leaves it to a theme, by the master's shape that it stands for.
fn has_its_groups_line(s: &diacraft_engine::Session, id: u32, member: u32) -> bool {
    let Some(theirs) = shape(s, member).master_shape else { return false };
    let Some(master) = shape(s, id).master.and_then(|master| doc(s).master(master)) else { return false };
    with_groups(master.shapes.iter().map(|top| (**top).clone())).iter().any(|(held, groups)| {
        held.id == theirs
            && held.sheet.cell("LineColor").and_then(|cell| cell.formula.text()).is_some_and(|formula| {
                groups.iter().any(|group| formula == format!("Sheet.{}!LineColor", group.id) && leaves_to_a_theme(group, "LineColor"))
            })
    })
}
