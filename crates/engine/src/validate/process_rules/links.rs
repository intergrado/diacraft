//! Link events and their partners: a throwing one leads to the catching one of the same name in its process. Many may lead to one. One without a name is another rule's.

use std::collections::HashSet;

use diacraft_bpmn::model::{Position, Trigger};
use diacraft_doc::Page;

use super::Compared;
use super::names::{self, Name};
use super::page_read::{PageRead, Process, process_of};
use super::reads::{ProcessReads, Stop};
use crate::solutions::process::graph::ElementKind;

pub(super) fn doubled_catches(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let catches = links(reads, &read, Position::Intermediate)?;
    names::doubled(reads, &read, &catches)
}

pub(super) fn catches_without_throw(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    without_partner(reads, page, Position::Intermediate, Position::IntermediateThrowing)
}

pub(super) fn throws_without_catch(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    without_partner(reads, page, Position::IntermediateThrowing, Position::Intermediate)
}

/// The link events at `position` that have a name which none at `other` has in the same process.
fn without_partner(reads: &mut ProcessReads<'_>, page: &Page, position: Position, other: Position) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let mut partners: HashSet<(Process, Name)> = HashSet::new();
    for (process, shape) in links(reads, &read, other)? {
        partners.extend(reads.name(&read, shape)?.map(|name| (process, name)));
    }
    let events = links(reads, &read, position)?;
    let mut alone = Vec::new();
    for (process, shape) in &events {
        if reads.name(&read, *shape)?.is_some_and(|name| !partners.contains(&(*process, name))) {
            alone.push(*shape);
        }
    }
    Ok(read.compared(alone, events.len()))
}

/// The link events at `position`, each with its process.
fn links(reads: &mut ProcessReads<'_>, read: &PageRead, position: Position) -> Result<Vec<(Process, u32)>, Stop> {
    reads.charge(read.graph.elements.len())?;
    let is_asked = |kind: ElementKind| matches!(kind, ElementKind::Event { position: at, trigger: Trigger::Link } if at == position);
    let events = read.elements().filter(|(_, element)| is_asked(element.kind));
    Ok(events.map(|(_, element)| (process_of(element), element.shape)).collect())
}
