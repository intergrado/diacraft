//! The gap that the list of a bulleted paragraph states where its row says none: to the next stop right of the bullet's start, which the tab distance of the
//! shape gives. The widths of a file have no faces, so the bullet's own width is no part of it.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Resolver, Shape, Sheet, SheetRef, Value};

use crate::read::values::label_widths::{DEFAULT_TAB, gap_of_the_stops};
use crate::write::paragraphs::runs::{Props, View};
use crate::write::paragraphs::text::TextEdit;

/// The `DefaultTabStop` that `sheet` states itself.
pub(crate) fn own_tab(sheet: &Sheet) -> Option<f64> {
    sheet.cell("DefaultTabStop").and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// The distance between the default tab stops that a shape of the sheet `sheet` shows: its own `DefaultTabStop`, else its text style's, else 0.5 in.
pub(crate) fn tab_of(resolver: &Resolver<'_>, sheet: &Sheet) -> f64 {
    let tab = own_tab(sheet).or_else(|| {
        let styled = resolver.resolve(&SheetRef::Style(sheet.links.text.unwrap_or(0)), &CellAddr::direct("DefaultTabStop"))?;
        styled.value.cell?.value.as_ref()?.number()
    });
    tab.filter(|tab| tab.is_finite()).unwrap_or(DEFAULT_TAB)
}

/// `props` with the gap that its words have, where it is a bulleted row's that states none.
pub(crate) fn with_gap(mut props: Arc<Props>, tab: f64) -> Arc<Props> {
    let Some(spec) = props.list.as_ref().filter(|spec| spec.gap.is_none()) else { return props };
    let gap = gap_of_the_stops(spec.ind_left.unwrap_or(0.0), spec.ind_first.unwrap_or(0.0), tab);
    let made = Arc::make_mut(&mut props);
    // Two rows of one set of cells under another tab distance are two lists.
    made.key.push_str(&format!("gap={gap};"));
    if let Some(spec) = made.list.as_mut() {
        spec.gap = Some(gap);
    }
    props
}

/// Says the gap of every paragraph of `views` that states none.
pub(crate) fn say_gaps(views: &mut [View], tab: f64) {
    for view in views {
        view.pp = view.pp.take().map(|row| with_gap(row, tab));
    }
}

/// [`say_gaps`] for both sides of the change of the text of `old` to that of `new`, each under its own shape's tab distance: the paragraphs that did not change keep their bytes.
pub(crate) fn say_edit_gaps(resolver: &Resolver<'_>, (old, new): (&Shape, &Shape), edit: Option<&mut TextEdit>) {
    let Some(edit) = edit else { return };
    say_gaps(&mut edit.old, tab_of(resolver, &old.sheet));
    say_gaps(&mut edit.new, tab_of(resolver, &new.sheet));
}
