//! The roles of some activities of a page, read and changed together.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::list::List;
use super::role::Role;
use super::role_change::RoleChange;
use super::roles::Roles;
use super::write::{Rows, write_all};
use crate::draw::{Problem, Reader, name_in_summary};
use crate::solutions::process::graph::activity_name;

/// The name and the roles of each of the shapes `at`. Refused, in words that name it, for a shape that is no activity.
pub(crate) fn read(doc: &Document, at: &[ShapeRef]) -> Result<Vec<(String, Roles)>, Problem> {
    let reader = Reader::new(doc);
    let told = at.iter().map(|shape| match activity_name(&reader, shape) {
        Some(name) => Ok((name, Roles::read(&reader, &SheetRef::Shape(shape.clone())))),
        None => {
            let name = name_in_summary(&reader, shape);
            Err(Problem::bad(format!("{name} is no activity. Only a Task and a Sub-Process say who does what.")))
        }
    });
    told.collect()
}

/// Makes `changes`, each of another role, on every one of the shapes `at`, or refuses all of it in words. An activity gets the four rows when a role is first set on it to something.
/// → how many activities changed.
pub(crate) fn change(doc: &mut Document, at: &[ShapeRef], changes: Vec<(Role, RoleChange)>) -> Result<usize, Problem> {
    let was = read(doc, at)?;
    let list = List::read(doc);
    let changes = changes.into_iter().map(|(role, change)| Ok((role, change.spelled(&list)?))).collect::<Result<Vec<_>, Problem>>()?;
    let mut written = Vec::new();
    for (shape, (_, roles)) in at.iter().zip(was) {
        let now = changed(&roles, &changes)?;
        if now != roles {
            written.push((shape.clone(), now));
        }
    }
    if !written.is_empty() {
        write_all(doc, &written, Rows::Made)?;
    }
    Ok(written.len())
}

/// What `roles` become by `changes`. A role that is set to nothing on an activity without its row stays without it.
fn changed(roles: &Roles, changes: &[(Role, RoleChange)]) -> Result<Roles, Problem> {
    let mut fault = None;
    let now = roles.changed(|role, value| {
        let as_it_was = value.map(str::to_owned);
        let Some((_, change)) = changes.iter().find(|(of, _)| *of == role) else { return as_it_was };
        match change.made_of(roles, role) {
            Ok(made) => made.filter(|made| value.is_some() || !made.is_empty()),
            Err(problem) => {
                fault.get_or_insert(problem);
                as_it_was
            }
        }
    });
    fault.map_or(Ok(now), Err)
}
