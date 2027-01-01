//! The styles of tables in one part, read in a pass of their own beside the styles every other cell reads.

use diacraft_container::xml::El;

use super::{CellStyle, Part, TableStyles, read};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::styles::style_set::props_of;
use crate::read::styling::styles::{Dia, Family, File, OdfStyle, PARAGRAPH, StyleSet, TEXT};
use crate::read::styling::words::WordsSaid;
use crate::read::values::names::{Names, Ns};

/// Reads what the styles of the part whose root is `root` say of tables into the reader. `set` takes the paragraph and text properties of the cell styles, so that the words of a cell
/// read them as any others.
pub(crate) fn read_part<'t>(r: &mut Reader, names: &mut Names<'t>, root: &'t El, file: File, set: &mut StyleSet) -> Result<(), OdgError> {
    let mut styles = std::mem::take(&mut r.scope.tables.styles);
    let read = containers(r, names, root, file, (set, &mut styles));
    r.scope.tables.styles = styles;
    read
}

fn containers<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    root: &'t El,
    file: File,
    (set, styles): (&mut StyleSet, &mut TableStyles),
) -> Result<(), OdgError> {
    for container in root.elements() {
        let mark = names.enter(container);
        let common = match names.element(container) {
            (Ns::Office, "styles") => Some(true),
            (Ns::Office, "automatic-styles") => Some(false),
            _ => None,
        };
        if let Some(common) = common {
            for child in container.elements() {
                let mark = names.enter(child);
                one(r, names, child, (!common).then_some(file), (set, styles))?;
                names.leave(mark);
            }
        }
        names.leave(mark);
    }
    Ok(())
}

/// What one child of a container of styles says of tables: a style, the default graphic style or a template; the last two only among the common styles.
fn one<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, part: Part, (set, styles): (&mut StyleSet, &mut TableStyles)) -> Result<(), OdgError> {
    match names.element(el) {
        (Ns::Style, "style") => named(r, names, el, part, (set, styles)),
        (Ns::Style, "default-style") if part.is_none() && names.attrs(el).peek(Ns::Style, "family") == Some("graphic") => {
            let mut style = read::cell(r, names, el)?;
            style.parent = None;
            styles.add_default(style);
            Ok(())
        }
        (Ns::Table, "table-template") if part.is_none() => styles.add_template(r, names, el),
        _ => Ok(()),
    }
}

/// A `style:style` of the family of cells, columns or rows of a table.
fn named<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    part: Part,
    (set, styles): (&mut StyleSet, &mut TableStyles),
) -> Result<(), OdgError> {
    let attrs = names.attrs(el);
    let Some(name) = attrs.peek(Ns::Style, "name").filter(|name| !name.is_empty()) else { return Ok(()) };
    match attrs.peek(Ns::Style, "family") {
        Some("table-cell") => {
            r.take_bytes(name.len())?;
            let mut style: CellStyle = read::cell(r, names, el)?;
            style.words = Some(words_of(r, names, el, part.unwrap_or(File::Styles), set)?);
            styles.add_cell(part, name, style);
        }
        Some("table-column") => {
            r.take_bytes(name.len())?;
            let style = read::column(r, names, el)?;
            styles.add_column(part, name, style);
        }
        Some("table-row") => {
            r.take_bytes(name.len())?;
            let style = read::row(r, names, el)?;
            styles.add_row(part, name, style);
        }
        _ => {}
    }
    Ok(())
}

/// The paragraph and text properties of a cell style as a style no reference finds, its place in `set`. Its parent is in the table's own store, not here.
fn words_of<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, file: File, set: &mut StyleSet) -> Result<usize, OdgError> {
    let mut props = [Vec::new(), Vec::new(), Vec::new()];
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let (at, table) = match names.element(child) {
            (Ns::Style, "paragraph-properties") => (1, PARAGRAPH),
            (Ns::Style, "text-properties") => (2, TEXT),
            _ => {
                names.leave(mark);
                continue;
            }
        };
        let read = props_of(r, names, child, table, None, None);
        if let Some(slot) = props.get_mut(at) {
            *slot = read;
        }
        names.leave(mark);
    }
    let bytes = props.iter().flatten().map(|(_, value)| value.text.len()).sum::<usize>();
    r.take_items(1 + props.iter().map(Vec::len).sum::<usize>())?;
    r.take_bytes(bytes)?;
    let at = set.list.len();
    set.list.push(OdfStyle {
        name: String::new(),
        display: None,
        family: Family::Paragraph,
        parent: None,
        common: false,
        default: false,
        file,
        props,
        tabs: None,
        dia: Dia::default(),
        sheet: None,
        odf: None,
        templates: Vec::new(),
        text_templates: Vec::new(),
        named: std::cell::Cell::new(false),
        remainder_at: None,
        spelled: Vec::new(),
        picture: Default::default(),
        secondary: None,
        image_opacity: None,
        words: WordsSaid::default(),
        walks: Default::default(),
    });
    Ok(at)
}
