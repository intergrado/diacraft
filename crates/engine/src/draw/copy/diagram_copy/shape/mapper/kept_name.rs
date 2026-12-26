//! The draw.io name that a shape read from a library keeps in its `User` rows (M-KEEP).

use diacraft_doc::{CellAddr, RowKey, Shape, SheetRef};
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::library;

use super::super::super::outline::{self, Section};
use super::{Mapper, bpmn_words, drawn_as_master, figure};
use crate::draw::read::Reader;

impl Mapper<'_, '_> {
    /// Whether the outline of a shape with no master is still the box it was read as, or none: a save then writes the shape by its name (see [`library_keys`]).
    pub(super) fn is_still_the_box(&self, sheet: &SheetRef) -> bool {
        let (sections, cut) = outline::shown_for(self.reader, sheet, self.rows, self.is_hidden(sheet));
        let size = Size::new(self.n(sheet, "Width"), self.n(sheet, "Height"));
        let walked = outline::walk_all(&sections, size);
        let named = match (sections.as_slice(), walked.as_slice()) {
            ([section], [Some(steps)]) if !cut => outline::named(section, steps, size, self.n(sheet, "Rounding").max(0.0)),
            _ => None,
        };
        sections.is_empty() && !cut || named.is_some_and(|keys| keys.iter().any(|(k, _)| *k == "rounded"))
    }
}

/// Whether the shape keeps the name of a draw.io library shape (`User.drawio_shape`): it was read from one, a stand-in or a master's instance, and a save writes it back under that name.
pub(in crate::draw::copy::diagram_copy) fn keeps_library_name(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    user_text(reader, sheet, "drawio_shape").is_some()
}

/// The text of the `User` row `name` of a shape, if it holds one.
pub(in crate::draw::copy::diagram_copy) fn user_text(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found).filter(|t| !t.is_empty())
}

/// The draw.io shape name a stand-in keeps (M-KEEP), and its icon key and value.
pub(super) fn stand_in(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(String, Option<(&'static str, String)>)> {
    let user = |name: &str| user_text(reader, sheet, name);
    let name = user("drawio_shape")?;
    let icon = user("drawio_icon").map(|value| {
        let key = match user("drawio_icon_key").as_deref() {
            Some("resIcon") => "resIcon",
            Some("prIcon") => "prIcon",
            Some("grIcon") => "grIcon",
            // A drawing read before the reader kept the key: by the shape's name.
            _ if name.ends_with("productIcon") => "prIcon",
            _ if name.contains(".group") => "grIcon",
            _ => "resIcon",
        };
        (key, value)
    });
    Some((name, icon))
}

/// The keys of a shape that a save writes by the draw.io name it keeps (S-R52): the name, the icon and what draws it as it is, a `direction` among them. `named` are the keys
/// of the outline that `sections` show, and `cut` says that some were not read. `None` for a shape that is written by its outline.
pub(super) fn library_keys(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    shape: &Shape,
    (sections, cut): (&[Section], bool),
    named: Option<&[(&'static str, String)]>,
) -> Option<Vec<(&'static str, String)>> {
    // A `tableRow`, a `table` and an outline of draw.io's own go back to their names while they draw what the name does, which this one does not.
    let library = |name: &str| !matches!(name, "tableRow" | "table") && figure::own_outline(name).is_none();
    let (name, icon) = stand_in(reader, sheet).filter(|(name, _)| library(name))?;
    // A library shape drawn as one of DiaCraft's masters goes back to its name while it is still that master's instance (S-R52): the outline shown is the master's, not the box.
    let master_row = drawn_as_master(reader, sheet, shape);
    // So does one drawn as a figure, while its outline is still the figure's: the outline's own key would draw over the library shape's, so it is not written.
    let figure_drawn = figure::drawn_as_figure(shape, &name, icon.as_ref().map(|(_, value)| value.as_str()), named);
    let of_figure = figure::is_drawn_as_one(shape, &name, icon.as_ref());
    let is_box = named.is_some_and(|keys| keys.iter().any(|(key, _)| *key == "rounded"));
    // A stand-in has no master: one that was drawn as a master and no longer is (an edit, a Replace Shape) is written by its outline, and so is one that a figure drew and
    // that shows another outline, or none.
    let by_name = master_row.is_some() || figure_drawn || shape.master.is_none() && !of_figure && (sections.is_empty() && !cut || is_box);
    if !by_name {
        return None;
    }
    let mut style = vec![("shape", name.clone())];
    style.extend(icon);
    // What chose the master among the rows of its name (a block arrow's `direction`, its notch; a BPMN event's `outline`) goes back with it, and what else drew it: a block arrow's shaft, and
    // a BPMN shape's `symbol`, `taskMarker` or `gwType` as its Shape Data says it now, so that draw.io draws it the same way. A block arrow, a BPMN or a C4
    // shape that stayed a box has what drew it kept beside its name.
    if let Some(row) = master_row {
        style.extend(bpmn_words::words(reader, sheet, shape, &name, row));
    } else if shape.master.is_none() {
        let turned = user_text(reader, sheet, library::DIRECTION_ROW).filter(|word| matches!(word.as_str(), "south" | "west" | "north"));
        style.extend(turned.map(|word| ("direction", word)));
        if let Some(kept) = user_text(reader, sheet, library::ARROW_VALUES_ROW) {
            style.extend(library::arrow_values_of(&kept).map(|(key, value)| (key, value.to_owned())));
        }
        if let Some(kept) = user_text(reader, sheet, library::VALUES_ROW) {
            style.extend(library::values_of(&name, &kept).map(|(key, value)| (key, value.to_owned())));
        }
    }
    if master_row.is_some() && name == library::KUBERNETES_ICON && !draws_no_words(reader, sheet) {
        style.push((library::LABEL_KEY, "1".to_owned()));
    }
    if master_row.is_none() && !figure_drawn {
        style.extend(named.into_iter().flatten().filter(|(key, value)| !(*key == "rounded" && value == "0")).cloned());
    }
    Some(style)
}

/// Whether the master's instance is in the form that draws no words (`User.Unlabelled`).
fn draws_no_words(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    reader.addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name("Unlabelled"), "Value")) != 0.0
}
