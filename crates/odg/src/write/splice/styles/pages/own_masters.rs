//! The pages that the save writes as a whole and that were read on a master page of the file: which name it again, and which are given it again ([`own_master`](crate::write::splice::styles::backgrounds::own_master)).

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::super::backgrounds::own_master::{kept_master, own_in_file, own_name};
use super::{PagePlan, layout_key};
use crate::index::PageSource;
use crate::read::MasterInfo;
use crate::write::changes::compare::{Diff, PageDiff};
use crate::write::changes::structure::Slot;
use crate::write::markup::scan::Scan;
use crate::write::{WriteError, WriteWork};

/// The master pages of the pages that stay in the file, by the layout cells that those pages have after the save.
#[derive(Default)]
pub(in crate::write::splice::styles) struct StayingPages {
    /// One for each layout, with no shapes: what a new page of those cells names.
    pub by_cells: HashMap<String, String>,
    /// And one for each layout and master page that the page was on in the file.
    by_origin: HashMap<(String, String), String>,
}

impl StayingPages {
    /// `shapeless` says whether a master page of the file, by name, holds no shapes. Each page is one look.
    pub(super) fn of(
        (diff, doc): (&Diff, &Document),
        content: &Scan,
        plans: &[PagePlan],
        shapeless: &dyn Fn(&str) -> bool,
        work: &mut WriteWork,
    ) -> Result<StayingPages, WriteError> {
        let mut out = StayingPages::default();
        // The master page each page has after the save, and whether its layout is edited where it is.
        let planned: HashMap<usize, (&str, bool)> = plans
            .iter()
            .filter_map(|pl| Some((pl.scan_page?, (pl.split.as_ref().map_or(&*pl.master, |s| &*s.master), pl.split.is_none()))))
            .collect();
        for p in diff.pages.iter().filter(|p| p.held_at.is_some()) {
            let PageSource::Page(k) = p.source else { continue };
            work.page_steps = work.page_steps.saturating_add(1);
            let Some(scan) = content.pages.get(k) else { continue };
            let Some(model) = doc.pages.get(p.page_at) else { continue };
            let Some(master) = planned.get(&k).map(|(m, _)| *m).or(scan.master.as_deref()) else { continue };
            // A copy this save makes of a master page is one of a master page with no shapes (a page whose master page holds shapes is refused when it is planned): it is
            // not in the file yet, so the file's master pages are not asked about it.
            let copy = planned.get(&k).is_some_and(|(_, in_place)| !*in_place);
            if model.back_page.is_none()
                && (copy || shapeless(master))
                && let Ok(key) = layout_key(&model.sheet)
            {
                if let Some(origin) = scan.master.clone() {
                    out.by_origin.entry((key.clone(), origin)).or_insert_with(|| master.to_owned());
                }
                out.by_cells.entry(key).or_insert_with(|| master.to_owned());
            }
        }
        work.check_steps()?;
        Ok(out)
    }
}

/// The master pages of the file that the pages `added` name again, each by the page's place in the model: those of the file that have the page's size and its look.
pub(super) fn in_the_file(
    added: &[&PageDiff],
    doc: &Document,
    masters: &[MasterInfo],
    work: &mut WriteWork,
) -> Result<HashMap<usize, String>, WriteError> {
    if added.is_empty() {
        return Ok(HashMap::new());
    }
    work.charge_steps(masters.len().saturating_add(added.len()))?;
    let mut places: HashMap<&str, usize> = HashMap::new();
    for (at, master) in masters.iter().enumerate() {
        places.entry(master.name.as_str()).or_insert(at);
    }
    let own = |page: &&PageDiff| {
        // (A page that shows a background page names that one's master page.)
        let model = doc.pages.get(page.page_at).filter(|model| model.back_page.is_none())?;
        let at = own_in_file(model, masters, |name| places.get(name).copied())?;
        Some((page.page_at, masters.get(at)?.name.clone()))
    };
    Ok(added.iter().filter_map(own).collect())
}

/// Takes the pages `handled`, which the plan of the background pages placed and counted, out of `named` and out of the counts `users` of the pages that name each master page.
pub(super) fn leave_to_the_plan(named: &mut HashMap<usize, String>, handled: &HashSet<usize>, users: &mut HashMap<String, usize>) {
    named.retain(|at, master| {
        let stays = !handled.contains(at);
        if !stays && let Some(count) = users.get_mut(master) {
            *count = count.saturating_sub(1);
        }
        stays
    });
}

/// What the other pages of `added` come to, those of `named` left out: the ones that name the master page that a page of the file has now which was on theirs (added to `named`), and those that are
/// given theirs again, by their places in the model. A page that was read on a master page that the drawing does not keep is none of them.
pub(super) fn given_again(
    (added, doc): (&[&PageDiff], &Document),
    staying: &StayingPages,
    named: &mut HashMap<usize, String>,
    work: &mut WriteWork,
) -> Result<HashSet<usize>, WriteError> {
    let mut again = HashSet::new();
    for page in added {
        work.charge_steps(1)?;
        let Some(model) = doc.pages.get(page.page_at).filter(|model| model.back_page.is_none() && !named.contains_key(&page.page_at)) else {
            continue;
        };
        let Some(own) = own_name(model) else { continue };
        let key = layout_key(&model.sheet).map_err(WriteError::Unsupported)?;
        if let Some(master) = staying.by_origin.get(&(key, own.to_owned())) {
            named.insert(page.page_at, master.clone());
            continue;
        }
        work.charge_steps(doc.ext.get().map_or(0, |ext| ext.odf.styles.len()))?;
        if kept_master(doc, own).is_some() {
            again.insert(page.page_at);
        }
    }
    Ok(again)
}

/// Puts the master pages `named` of the pages that the save adds, each by the page's place in the model, among `masters`, beside the place of the page's element in the part made.
pub(super) fn name(
    named: HashMap<usize, String>,
    made_page: &HashMap<Slot, usize>,
    masters: &mut HashMap<usize, (usize, String)>,
) -> Result<(), WriteError> {
    for (page_at, master) in named {
        let made = made_page.get(&Slot::New(page_at)).copied();
        masters.insert(page_at, (made.ok_or(WriteError::Mismatch("a page that was added is not among the pages the save leaves"))?, master));
    }
    Ok(())
}
