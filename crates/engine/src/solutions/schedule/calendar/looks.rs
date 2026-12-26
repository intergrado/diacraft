//! The looks of a calendar's members across a build, which makes them again with new `ID`s: a day takes the look of the day of its date, and a new day follows its calendar.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape};
use jiff::civil::Date;

use super::super::parts::{self, Look, Looks, own_user};
use super::{Kind, members_of, settings_of};
use crate::draw::{Problem, require_shape};

/// What a calendar's members showed before a build.
pub(super) struct Held {
    looks: Looks<Key>,
    /// What a new member of each part reads of the theme: what the first old member of that part read.
    kin: HashMap<u32, Look>,
}

/// What names a member from one build to the next: its part (`User.CalPart`) and its day (`User.CalDay`), or, for a member of no day, its place among those of its part.
type Key = (u32, i64);

/// The whole number the `User` row `row` of the member holds itself.
#[expect(clippy::cast_possible_truncation, reason = "a part number and a day serial are small whole numbers")]
fn held_number(member: &Shape, row: &str) -> Option<i64> {
    own_user(member, row).map(|n| n.round() as i64)
}

/// The members of `members` that a build made, each under its key.
fn keyed<'a>(members: impl IntoIterator<Item = &'a Arc<Shape>>) -> Vec<(Key, &'a Shape)> {
    let mut places: HashMap<u32, i64> = HashMap::new();
    members
        .into_iter()
        .filter_map(|member| {
            let part = u32::try_from(held_number(member, "CalPart")?).ok()?;
            let day = held_number(member, "CalDay").unwrap_or_else(|| {
                let place = places.entry(part).or_default();
                *place = place.saturating_sub(1);
                *place
            });
            Some(((part, day), &**member))
        })
        .collect()
}

/// The looks of the members of calendar `id` of `page`, of kind `kind`, taken before they are replaced. What the build gave them for the settings the calendar holds is not a person's.
pub(super) fn take(doc: &Document, page: u32, id: u32, kind: Kind, today: Date) -> Result<Held, Problem> {
    let at = require_shape(doc, page, id)?;
    let old = doc.shape(&at).map(|group| keyed(group.children.iter())).unwrap_or_default();
    // A calendar built for the first time has no member to take a look from.
    if old.is_empty() {
        return Ok(Held { looks: Looks::of(doc, std::iter::empty()), kin: HashMap::new() });
    }
    let size = (parts::frame_number(doc, page, id, "Width").unwrap_or(1.0), parts::frame_number(doc, page, id, "Height").unwrap_or(1.0));
    let mut next = 0_u32;
    let built = settings_of(doc, page, id, kind, today).map_or_else(
        |_| Vec::new(),
        |set| {
            members_of(kind, &set, size, &mut || {
                next = next.saturating_add(1);
                next
            })
            .0
        },
    );
    let given: HashMap<Key, &Shape> = keyed(&built).into_iter().collect();
    let mut kin = HashMap::new();
    for (key, shape) in &old {
        kin.entry(key.0).or_insert_with(|| Look::of(doc, shape, given.get(key).copied()).theme_only());
    }
    let looks = Looks::of(doc, old.iter().map(|(key, shape)| (*key, *shape, given.get(key).copied())));
    Ok(Held { looks, kin })
}

/// Gives each member of calendar `id` just built the look of the member it replaces, or else what a member of its part reads of the theme.
pub(super) fn give(doc: &mut Document, page: u32, id: u32, held: &Held) -> Result<(), Problem> {
    if held.looks.is_empty() {
        return Ok(());
    }
    let at = require_shape(doc, page, id)?;
    let built: Vec<(Key, u32)> =
        doc.shape(&at).map(|group| keyed(group.children.iter()).into_iter().map(|(k, m)| (k, m.id)).collect()).unwrap_or_default();
    for (key, member) in built {
        if let Some(look) = held.looks.get(&key).or_else(|| held.kin.get(&key.0)) {
            look.put(doc, page, member)?;
        }
    }
    Ok(())
}
