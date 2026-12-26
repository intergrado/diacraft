//! Who holds a detail: whatever draws the element that it stands on takes it, unless the drawing says the same.

use std::collections::HashSet;

use diacraft_container::xml::El;

use super::left::{texts, values};
use super::{Answer, DETAILS, Detail, Entry, Kept, Once, Unless};
use crate::model::{Of, Settings};

impl<'a> Kept<'a> {
    /// Notes which ids the settings of the file name by a whole value or a whole text, of those that are kept only when something names them.
    pub(crate) fn settle(&mut self) {
        let id = |detail: &Detail<'a>| if let Unless::Unnamed(id) = detail.unless { Some(id) } else { None };
        let details = || self.held.iter().flat_map(|held| &held.details).chain(self.roots.details().map(|(detail, _)| detail));
        let ids: HashSet<&'a str> = details().filter_map(id).filter(|id| !id.is_empty()).collect();
        if ids.is_empty() {
            return;
        }
        let mut named = Once::default();
        for held in &self.held {
            values(&held.part.attributes, &ids, &mut named);
            texts(&held.part.content, &ids, &mut named);
        }
        details().for_each(|detail| detail.within.name(&ids, &mut named));
        self.named.extend(named.iter());
    }

    /// Whether every data association among the details at `places` is one of `lines`, those that a line shows.
    pub(crate) fn are_lines(&self, places: &[usize], lines: &HashSet<*const El>) -> bool {
        let mut details = places.iter().filter_map(|place| self.held.get(*place)).flat_map(|held| &held.details);
        details.all(|detail| if let Unless::Line(line) = detail.unless { lines.contains(&line) } else { true })
    }

    /// The data associations that the flows for which `is_drawn` holds are, by where they are in memory.
    pub(crate) fn lines(&self, is_drawn: impl Fn(usize) -> bool) -> HashSet<*const El> {
        self.lines.iter().filter(|(_, flow)| is_drawn(**flow)).map(|(line, _)| *line).collect()
    }

    /// Whether something drawn was asked for the details at one of `places`.
    pub(crate) fn is_offered(&self, places: &[usize]) -> bool {
        places.iter().any(|place| self.held.get(*place).is_some_and(|held| held.is_offered))
    }

    /// Gives `to` the details at `places` that `named` has a part for, each as `answer` says of it. When the memory is not enough nothing more is copied, and [`Kept::check`] says so.
    pub(crate) fn give_details(
        &mut self,
        to: &mut Entry<'a>,
        places: &[usize],
        named: impl Fn(Of) -> Option<Of>,
        answer: impl Fn(Of, &Detail<'a>) -> Answer,
    ) {
        for place in places {
            let Some(held) = self.held.get_mut(*place) else { continue };
            let Some(of) = named(held.part.of) else { continue };
            held.is_offered = true;
            let mut details = El { name: DETAILS.to_owned(), attrs: Vec::new(), children: Vec::new() };
            let mut beside = None;
            for detail in &mut held.details {
                let given = match answer(of, detail) {
                    Answer::Drops => continue,
                    Answer::Takes => None,
                    Answer::TakesBeside(given) => Some(given),
                };
                if matches!(detail.unless, Unless::Unnamed(id) if !self.named.contains(id)) {
                    continue;
                }
                let Some(left) = self.left.checked_sub(detail.bytes()).filter(|_| !self.is_out) else {
                    self.is_out = true;
                    return;
                };
                self.left = left;
                detail.is_given = true;
                self.whole.extend(detail.source.map(std::ptr::from_ref));
                detail.put_into(&mut details);
                detail.names.iter().for_each(|id| to.names.add(id));
                beside = given.or(beside);
            }
            if !details.attrs.is_empty() || !details.children.is_empty() {
                to.add(of, details, held.was, beside);
            }
        }
    }

    /// Ends the filling of `entry`, whose names lead to root elements now.
    pub(crate) fn close(&mut self, entry: Entry<'a>) -> Settings {
        let (mut settings, names) = entry.close();
        settings.names = self.roots.reach(&names);
        settings
    }
}
