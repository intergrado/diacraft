//! Where the tab stops of a style stand: the one list that equal stops are shared as, and that list counted from the edge of the text for the paragraph that uses it.

use std::rc::Rc;

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::hashes::tab_hash;
use crate::read::styling::props::View;
use crate::read::styling::styles::{Kind, P, Tab};
use crate::read::values::units::Length;

impl Reader<'_> {
    /// The one list a style's tab stops are shared as, made when the style is read: a list equal to one an earlier style holds is that list,
    /// found by a hash of its stops and then by comparing them, so equal lists are one list and two lists that are not the same list are
    /// different ones. A shape-style pair then compares the lists it shows by identity (`styling::sheets::same_tabs`) and reads no stop, however many
    /// stops (up to `styling::styles::MOST_TABS`) the styles hold; the walk is made here, for each style read, and its stops are counted
    /// ([`crate::ReadWork::tab_stops_walked`]).
    pub(crate) fn shared_tabs(&mut self, tabs: Vec<Tab>) -> Rc<[Tab]> {
        let hash = tab_hash(&tabs);
        // The hash walks the stops once, and each list of the same hash and length is walked once to compare it.
        let mut walked = tabs.len();
        let mut same = None;
        for list in self.tab_lists_by_hash.get(&hash).map_or(&[][..], Vec::as_slice) {
            if list.len() != tabs.len() {
                continue;
            }
            walked = walked.saturating_add(tabs.len());
            if **list == *tabs {
                same = Some(Rc::clone(list));
                break;
            }
        }
        self.report.work.tab_stops_walked = self.report.work.tab_stops_walked.saturating_add(walked as u64);
        match same {
            Some(list) => list,
            None => {
                let made: Rc<[Tab]> = Rc::from(tabs);
                self.tab_lists_by_hash.entry(hash).or_default().push(Rc::clone(&made));
                made
            }
        }
    }

    /// The stops `tabs`, whose places a file counts from the indent of the paragraph that uses them (ODF 1.4 Part 3 §20.440), counted from the edge of the text as a row of `Tabs` counts them: the
    /// indent is the `fo:margin-left` that the chain `view` gives. They are as they are where the default paragraph style says that places are counted from the margin. **One list is made once for
    /// each indent**, however many shapes ask for it.
    pub(crate) fn tabs_from_the_edge(&mut self, view: &View<'_>, tabs: Option<Rc<[Tab]>>) -> Result<Option<Rc<[Tab]>>, OdgError> {
        let Some(tabs) = tabs else { return Ok(None) };
        if self.tabs_from_margin {
            return Ok(Some(tabs));
        }
        let indent = view.length(self, Kind::Paragraph, P::MarginLeft).map_or(0.0, |length| length.inches);
        if indent == 0.0 {
            return Ok(Some(tabs));
        }
        let asked = (tabs.as_ptr() as usize, indent.to_bits());
        if let Some(made) = self.tabs_indented.get(&asked) {
            return Ok(Some(Rc::clone(made)));
        }
        self.take_items(tabs.len())?;
        let moved = tabs
            .iter()
            .map(|tab| Tab { position: Length { inches: tab.position.inches + indent, unit: tab.position.unit }, alignment: tab.alignment });
        let made = self.shared_tabs(moved.collect());
        self.tabs_indented.insert(asked, Rc::clone(&made));
        Ok(Some(made))
    }
}
