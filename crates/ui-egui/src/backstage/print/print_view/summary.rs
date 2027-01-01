//! What the Print view says of the paper of the page on view, in lines.

use diacraft_engine::print::JobPlan;
use diacraft_i18n::{filled, tl, tn};

use super::sheet_lines;
use crate::panes::measure::regional;

/// What the page on view says of its paper, in lines: the paper and the way it is held, the scale, and the sheets. And, for a print of several
/// pages, how many pages and sheets in all.
pub(crate) fn summary(plan: &JobPlan, sheet: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    if plan.pages.len() > 1 {
        let pages = tn!(count(plan.pages.len()), "{n} page", "{n} pages");
        let sheets = tn!(count(plan.sheet_count()), "{n} sheet", "{n} sheets");
        lines.push(filled(tl!("{pages}, {sheets} in all."), &[("pages", &pages), ("sheets", &sheets)]));
    }
    let Some((page, on_view)) = plan.sheet(sheet) else { return lines };
    let inches = |n: f64| {
        let text = format!("{n:.2}");
        regional(text.trim_end_matches('0').trim_end_matches('.'))
    };
    // What a print of a part or of a selection keeps of the page.
    if let Some(area) = page.area {
        let (width, height) = (inches(area.width()), inches(area.height()));
        let form = tl!("The part in view: {width} by {height} inches of {page}.");
        lines.push(filled(form, &[("width", &width), ("height", &height), ("page", &page.name)]));
    }
    match on_view.shapes.as_ref().map(|ids| ids.len()) {
        Some(1) => lines.push(tl!("Only the shape selected.").to_owned()),
        Some(n) => lines.push(tn!(count(n), "Only the {n} shape selected.", "Only the {n} shapes selected.")),
        None => {}
    }
    let paper = if page.paper_known {
        page.paper.name.to_owned()
    } else {
        tl!("{paper} (the paper is not one DiaCraft knows)").replace("{paper}", page.paper.name)
    };
    let (width, height) = (inches(page.sheet_size.0), inches(page.sheet_size.1));
    let form = tl!("{page}: {paper}, {way}, {width} by {height} inches.");
    let way = sheet_lines::orientation_word(page.orientation);
    lines.push(filled(form, &[("page", &page.name), ("paper", &paper), ("way", way), ("width", &width), ("height", &height)]));
    let percent = page.scale * 100.0;
    if (percent - 100.0).abs() < 0.05 {
        lines.push(tl!("Prints at 100%.").to_owned());
    } else {
        lines.push(tl!("Prints at {percent}%.").replace("{percent}", &inches(percent)));
    }
    lines.extend(sheet_lines::of(page));
    lines
}
