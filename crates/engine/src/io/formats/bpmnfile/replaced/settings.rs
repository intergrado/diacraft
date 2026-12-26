//! Which settings of other programs the file that would be replaced holds and the new one lacks. Each is looked for on the element with the same id in the new file, and on the
//! root of the new one for the root. An element without an id is matched by its settings alone. A setting on an element that the new file lacks is not asked about: the person took it out.
//! Those inside a technical detail are looked for in the details of that element.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use diacraft_bpmn::model::{Drawing, Of, Part, Single, Spaces, singles, singles_within};

use super::count;
use super::places::{On, every_part, held};
use crate::drawiofile::written::CASE_CHARS;

/// The settings of the new file, and what it holds.
#[derive(Default)]
struct Index<'a> {
    /// The settings on each thing, by which part of its holder's entry they are.
    on: BTreeMap<(On<'a>, Of), BTreeSet<Rc<str>>>,
    /// Every setting, for the elements without an id.
    all: BTreeSet<Rc<str>>,
    /// Those of the resources.
    resources: BTreeSet<Rc<str>>,
    /// The elements that have an id, the root elements among them, and the resources by name.
    held: BTreeSet<On<'a>>,
}

impl<'a> Index<'a> {
    fn of(new: &'a Drawing, spaces: &mut Spaces<'a>, work: &mut u64) -> Index<'a> {
        let mut index = Index { held: held(new), ..Index::default() };
        index.held.extend(new.roots.iter().map(|root| On::Element(&root.id)));
        for (on, part) in every_part(new) {
            for Single { form, .. } in every_setting(part, spaces) {
                count(work, &form);
                // One text for all that hold it.
                let form: Rc<str> = form.into();
                if matches!(on, On::Resource(_)) {
                    index.resources.insert(Rc::clone(&form));
                }
                index.all.insert(Rc::clone(&form));
                index.on.entry((on, part.of)).or_default().insert(form);
            }
        }
        index
    }

    /// Whether the new file lacks the setting `form`, a part `of` what stands on `on` in the old one, and the person did not take that out.
    fn lacks(&self, on: On<'_>, of: Of, form: &str) -> bool {
        let is_there = || self.on.get(&(on, of)).is_some_and(|forms| forms.contains(form));
        match on {
            On::Root => !is_there(),
            On::Element("") => !self.all.contains(form),
            On::Element(_) => self.held.contains(&on) && !is_there(),
            On::Resource(_) => self.held.contains(&on) && !self.resources.contains(form),
        }
    }
}

/// The namespaces of the settings of `old` that `new` lacks, each once, in the order of the old file and cut as a note cuts them, and how much work that took: the length of what was compared.
pub(super) fn missing<'a>(old: &'a Drawing, new: &'a Drawing) -> (Vec<String>, u64) {
    let mut work = 0;
    // One for both files: their forms are compared.
    let mut numbers = Spaces::default();
    let index = Index::of(new, &mut numbers, &mut work);
    let (mut spaces, mut seen) = (Vec::new(), BTreeSet::new());
    for (on, part) in every_part(old) {
        for Single { space, form } in every_setting(part, &mut numbers) {
            count(&mut work, &form);
            if index.lacks(on, part.of, &form) {
                let space: String = space.chars().take(CASE_CHARS).collect();
                if seen.insert(space.clone()) {
                    spaces.push(space);
                }
            }
        }
    }
    (spaces, work)
}

/// The settings of `part`, its own and then those inside its technical details.
fn every_setting<'a>(part: &'a Part, spaces: &mut Spaces<'a>) -> Vec<Single<'a>> {
    let mut found = singles(part, spaces);
    found.extend(singles_within(part, spaces));
    found
}
