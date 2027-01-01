//! The root style and the style sheets.
//!
//! * **The root** (`ID` 0, `No Style`) starts from the root style DiaCraft writes for a new drawing (`Document::new_blank`, the engine's
//!   `file.new`), never from another producer's defaults, and each property the default `graphic` and `paragraph` styles set replaces its
//!   cell. Where both set one, the paragraph style's wins for text, as it is the family a paragraph asks first.
//! * **A style sheet** is made of each common style of family `graphic` or `paragraph`, in document order, with `ID`s from 1. Its
//!   `NameU` is the `style:name` exactly as written, encoded characters and all, and its `Name` the `style:display-name`, or the name.
//!   Its parent is the target of its three links, the root when it has none. It holds the cells its own properties set, nothing more:
//!   a paragraph style only text cells.

mod spelling;

use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Held, Links, RowKey, Sheet, Style};

use super::props::{self, Base, Out, SaidCells, Serves, View};
use super::stop_trans;
use super::styles::{Family, Kind, P, Resolved, Resolver, StyleSet, Tab};
use super::texts::StyleTexts;
use crate::error::{LimitKind, OdgError};
use crate::read::kept::held;
use crate::read::kept::stamps::TextStamps;
use crate::read::{Reader, cost, values};

/// The root and the style sheets, by `ID` (the root first), and what conversions need of them.
#[derive(Default)]
pub(crate) struct Sheets {
    styles: Vec<Style>,
    /// The root's values for what no chain says.
    pub base: Option<Base>,
    /// The default styles as the last layers of every view: the paragraph default, then the graphic default.
    pub defaults: Vec<(Rc<Resolved>, Serves)>,
    /// The margins of the root that a new drawing of DiaCraft's own has, before the default styles.
    pub blank_margins: Vec<(&'static str, Cell)>,
}

impl Sheets {
    /// The styles, the root first, for the document.
    pub(crate) fn into_styles(self) -> Vec<Arc<Style>> {
        self.styles.into_iter().map(Arc::new).collect()
    }

    /// The most links up the style sheets a lookup follows: the parent chain the resolver follows is at most 64 deep, so a longer one is not
    /// walked for a shape.
    pub(crate) const MOST_LINKS: usize = 66;

    /// The number in the cell `name` of style sheet `id`, or of the nearest sheet up its links that holds one (the line link when the cell is a
    /// line cell, else the fill link: the walk follows the one family, up to the root); `None` when none does.
    pub(crate) fn number(&self, id: u32, name: &str) -> Option<f64> {
        let next = |links: Links| if name == "FillPattern" { links.fill } else { links.line };
        self.nearest(id, &CellAddr::direct(name), next)?.value.as_ref().and_then(diacraft_doc::Value::number)
    }

    /// The cell `name` in row 0 of `section`, a section of a text, of style sheet `id`, or of the nearest sheet up its text links that holds one.
    pub(crate) fn text_cell(&self, id: u32, section: &str, name: &str) -> Option<&Cell> {
        self.nearest(id, &CellAddr::in_row(section, None, RowKey::Ix(0), name), |links| links.text)
    }

    /// The cell at `address` of style sheet `id`, or of the nearest sheet that holds one, each sheet followed by the one that `next` says of its links.
    fn nearest(&self, id: u32, address: &CellAddr, next: impl Fn(Links) -> Option<u32>) -> Option<&Cell> {
        let mut at = id;
        // Links go up and end at the root, whose links name itself or nothing: a bound keeps a malformed chain from looping.
        for _ in 0..Sheets::MOST_LINKS {
            let style = self.styles.get(at as usize).filter(|s| s.id == at)?;
            if let diacraft_doc::Lookup::Found(cell) = style.sheet.lookup(address) {
                return Some(cell);
            }
            let above = next(style.sheet.links)?;
            if above == at {
                return None;
            }
            at = above;
        }
        None
    }

    /// The root's values.
    pub(crate) fn base(&self) -> Base {
        self.base.unwrap_or(Base { size: 0.0, weight: 0.0, style_bits: 0 })
    }
}

/// The root's cell `name` (and of a row of `section`) as a number.
fn root_number(root: &Style, section: Option<&str>, name: &str) -> Option<f64> {
    let addr = match section {
        None => CellAddr::direct(name),
        Some(section) => CellAddr::in_row(section, None, RowKey::Ix(0), name),
    };
    match root.sheet.lookup(&addr) {
        diacraft_doc::Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
        _ => None,
    }
}

/// Puts the cells of a conversion into `sheet`: direct cells under it, the `Paragraph`, `Character` and `Tabs` cells in row 0 of their
/// sections, and the gradient's stops as the rows of `FillGradient` (`GradientStopColor` and `GradientStopPosition`, the cells the renderer and a VSDX file
/// read), with the rows past them deleted up to `stops_through`. Each cell is taken from the document's total first.
pub(crate) fn apply(r: &mut Reader, sheet: &mut Sheet, out: Out) -> Result<(), OdgError> {
    r.take_cells(out.cells())?;
    let stop_rows = out.stops.as_ref().map_or(0, Vec::len);
    let deleted = if stop_rows == 0 { 0 } else { out.stops_through.saturating_sub(stop_rows) };
    // The rows these cells go in: a paragraph's, a run's, one for each stop and each deleted row past them, and one for the tab stops.
    let stops_in = stop_rows.max(out.stop_trans.map_or(0, |(_, rows)| rows));
    let rows = usize::from(!out.paragraph.is_empty()) + usize::from(!out.character.is_empty()) + stops_in + deleted + usize::from(out.tabs.is_some());
    r.take_items(rows.saturating_mul(cost::ROW))?;
    let model = |e: diacraft_doc::DocError| OdgError::Model(e);
    for (name, cell) in out.direct {
        sheet.set_cell(&CellAddr::direct(name), cell).map_err(model)?;
    }
    for (section, list) in [("Paragraph", out.paragraph), ("Character", out.character)] {
        for (name, cell) in list {
            sheet.set_cell(&CellAddr::in_row(section, None, RowKey::Ix(0), name), cell).map_err(model)?;
        }
    }
    if let Some(stops) = out.stops {
        for (i, (colour, position)) in stops.into_iter().enumerate() {
            let ix = RowKey::Ix(u32::try_from(i).unwrap_or(u32::MAX));
            sheet.set_cell(&CellAddr::in_row("FillGradient", None, ix.clone(), "GradientStopColor"), colour).map_err(model)?;
            sheet.set_cell(&CellAddr::in_row("FillGradient", None, ix, "GradientStopPosition"), position).map_err(model)?;
        }
        let key = diacraft_doc::SectionKey::new("FillGradient", None);
        for i in stop_rows..stop_rows.saturating_add(deleted) {
            sheet.row_mut(&key, &RowKey::Ix(u32::try_from(i).unwrap_or(u32::MAX))).map_err(model)?.del = true;
        }
    }
    if let Some((trans, rows)) = out.stop_trans {
        for i in 0..rows {
            let ix = RowKey::Ix(u32::try_from(i).unwrap_or(u32::MAX));
            sheet.set_cell(&CellAddr::in_row("FillGradient", None, ix, "GradientStopColorTrans"), values::cells::plain(trans)).map_err(model)?;
        }
    }
    if let Some(tabs) = out.tabs {
        for (name, cell) in props::tab_cells(&tabs) {
            sheet.set_cell(&CellAddr::in_row("Tabs", None, RowKey::Ix(0), &name), cell).map_err(model)?;
        }
    }
    Ok(())
}

/// The conversion of a style's properties: which cells, given what it owns and the view it reads through. `text_only` leaves out the
/// fill, line and shadow cells (a paragraph style's sheet). Tab stops are the caller's, which knows whose they are.
pub(crate) fn convert<'a>(
    r: &mut Reader,
    texts: &mut StyleTexts<'a>,
    view: &View<'a>,
    own: props::Own<'_>,
    size: Option<f64>,
    base: &Base,
    text_only: bool,
) -> Result<Out, OdgError> {
    let mut out = Out::default();
    if !text_only {
        props::line_fill(r, view, own, base, &mut out);
    }
    props::text_block(r, view, own, &mut out);
    props::paragraph(r, view, own, &mut out);
    props::character(r, props::CharacterInput { texts, view, own, size, base, slot: diacraft_fonts::script::FontSlot::Latin, out: &mut out })?;
    Ok(out)
}

/// The font size a view gives text, in inches: the nearest style that sets `fo:font-size`, with a percentage of its parent's;
/// past the chain, `base`. `None` when nothing in the view sets it.
pub(crate) fn view_size(r: &mut Reader, set: &StyleSet, res: &mut Resolver, view: &View<'_>, base: f64) -> Option<f64> {
    let hit = view.hit(r, Kind::Text, P::FontSize)?;
    Some(res.font_size(r, set, hit.found.style, base))
}

/// Builds the root and the style sheets (step 3 of the read).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style bits are clamped to 0 to 255")]
pub(crate) fn build(r: &mut Reader, set: &mut StyleSet, res: &mut Resolver) -> Result<Sheets, OdgError> {
    res.prepare(r, set);
    let blank = Document::new_blank();
    let mut root: Style = blank.styles.get(0).map(|s| Style::clone(s)).unwrap_or_default();
    let blank_margins = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]
        .into_iter()
        .filter_map(|name| Some((name, root.sheet.cell(name)?.clone())))
        .collect();
    let mut base = Base {
        size: root_number(&root, Some("Character"), "Size").unwrap_or(0.0),
        weight: root_number(&root, None, "LineWeight").unwrap_or(0.0),
        style_bits: root_number(&root, Some("Character"), "Style").map_or(0, |s| s.clamp(0.0, 255.0) as u32),
    };
    let mut defaults = Vec::new();
    if let Some(at) = set.default_of(Family::Paragraph) {
        defaults.push((res.resolved(r, set, at)?, Serves::ParagraphDefault));
    }
    if let Some(at) = set.default_of(Family::Graphic) {
        defaults.push((res.resolved(r, set, at)?, Serves::GraphicDefault));
    }
    // The root: every property the default styles set.
    root_sheet(r, set, res, &defaults, &mut root, &mut base)?;
    hold_default_fill(r, set, &mut root)?;
    // The style sheets: `ID`s first, in document order, so that a parent later in the file is linked.
    let order = number_sheets(r, set)?;
    // The ids are given, so the set is only read from here on: its texts are cached for as long as it is borrowed.
    let built = build_sheet_styles(r, set, res, &base, &defaults, &order)?;
    let mut styles = Vec::with_capacity(1 + built.len());
    styles.push(root);
    styles.extend(built);
    Ok(Sheets { styles, base: Some(base), defaults, blank_margins })
}

/// Holds on the root the gradient, hatch or picture that the default graphic style fills with, which its cells only approximate, with the stamp of those cells: a copy of a shape that takes its
/// fill from there says it whole ([`crate::write::held_of_copy`]).
fn hold_default_fill(r: &mut Reader, set: &StyleSet, root: &mut Style) -> Result<(), OdgError> {
    let Some(style) = set.default_of(Family::Graphic).and_then(|at| set.get(at)) else { return Ok(()) };
    for template in style.templates.iter().filter(|template| matches!(template.value, held::Value::FillStyle | held::Value::HatchFill)) {
        r.take_items(cost::HELD)?;
        let stamp = template.value.stamp(&root.sheet);
        root.ext.make_mut().odf.held.push(Held { group: template.value.group(), stamp, attrs: template.attrs.clone(), kept: template.kept.clone() });
    }
    Ok(())
}

/// The root: every property the default styles set.
fn root_sheet(
    r: &mut Reader,
    set: &StyleSet,
    res: &mut Resolver,
    defaults: &[(Rc<Resolved>, Serves)],
    root: &mut Style,
    base: &mut Base,
) -> Result<(), OdgError> {
    let mut texts = StyleTexts::of(set);
    let view = View { set, layers: defaults.to_vec() };
    let own = |kind: Kind, p: P| defaults.iter().any(|(d, _)| d.get(kind, p).is_some());
    let size = view_size(r, set, res, &view, base.size);
    let mut out = convert(r, &mut texts, &view, &own, size, base, false)?;
    stop_trans::Styles { set, res: &mut *res, defaults: &[] }.put(r, &view, &own, None, &mut out)?;
    unstated_defaults(&mut out.paragraph);
    if r.report.fixed_unstated_letters && view.colour_level(r).is_some() {
        r.report.fixed_unstated_letters = false;
    }
    colour_of_root(&mut out.character, r.report.fixed_unstated_letters);
    // Nothing is under the root to delete rows of.
    out.stops_through = 0;
    if view.tabs().is_some() {
        out.tabs = r.tabs_from_the_edge(&view, view.tabs().cloned())?;
    }
    let mut sheet = Sheet::clone(&root.sheet);
    apply(r, &mut sheet, out)?;
    root.sheet = Arc::new(sheet);
    if let Some(size) = size {
        base.size = size;
        // Nothing after the root takes a default style's share again, of the root's own size.
        for at in [Family::Paragraph, Family::Graphic].into_iter().filter_map(|family| set.default_of(family)) {
            res.settle_share(at, size);
        }
    }
    Ok(())
}

/// Leaves the root's own black where the default styles or the generator say black.
fn colour_of_root(character: &mut Vec<(&'static str, Cell)>, fixed_unstated_letters: bool) {
    if character.iter().any(|(name, _)| *name == "Color") {
        character.retain(|(name, cell)| *name != "Color" || cell.value.as_ref().is_none_or(|value| value.text() != "#000000"));
    } else if !fixed_unstated_letters {
        character.push(("Color", Cell::automatic_colour()));
    }
}

/// **A paragraph that says no alignment is left-aligned, and one that says no line height stands at a single line, as the program that wrote the file draws it**: the root
/// starts from DiaCraft's own, which centres a paragraph and spaces its lines 1.2 to the line, and a file whose default styles say neither is not DiaCraft's root. A file DiaCraft wrote says its root's
/// two on the default graphic style, so it reads back as written. A line height of `normal` sets no cell, so it reads as the single line too. → how many cells were put.
pub(crate) fn unstated_defaults(paragraph: &mut Vec<(&'static str, Cell)>) -> usize {
    let mut unstated = vec![("HorzAlign", 0.0), ("SpLine", -1.0)];
    unstated.retain(|(name, _)| !paragraph.iter().any(|(held, _)| held == name));
    let put = unstated.len();
    paragraph.extend(unstated.into_iter().map(|(name, value)| (name, values::cells::plain(value))));
    put
}

/// The style sheets' `ID`s from 1, in document order, refusing more than the limit.
fn number_sheets(r: &mut Reader, set: &mut StyleSet) -> Result<Vec<usize>, OdgError> {
    let order = set.sheet_styles();
    let most = r.limits.max_styles.min(diacraft_doc::MAX_STYLES);
    if order.len() >= most {
        return Err(OdgError::Limit { kind: LimitKind::Styles, max: most as u64 });
    }
    for (i, &at) in order.iter().enumerate() {
        set.set_sheet(at, u32::try_from(i + 1).unwrap_or(u32::MAX));
    }
    Ok(order)
}

/// The style sheets, each from its cells and what no cell reads.
fn build_sheet_styles(
    r: &mut Reader,
    set: &StyleSet,
    res: &mut Resolver,
    base: &Base,
    defaults: &[(Rc<Resolved>, Serves)],
    order: &[usize],
) -> Result<Vec<Style>, OdgError> {
    let mut texts = StyleTexts::of(set);
    let mut stamps = TextStamps::default();
    let mut built = Vec::with_capacity(order.len());
    for &at in order {
        let Some(style) = set.get(at) else { continue };
        let (id, family) = (style.sheet.unwrap_or(0), style.family);
        r.take_bytes(style.name.len() + style.display.as_ref().map_or(0, String::len))?;
        let name_u: Arc<str> = Arc::from(style.name.as_str());
        let name: Arc<str> = style.display.as_deref().map_or_else(|| Arc::clone(&name_u), Arc::from);
        let parent = res.parent_of(at).and_then(|p| res.link(r, set, p)).and_then(|p| set.get(p)).and_then(|p| p.sheet).unwrap_or(0);
        let resolved = res.resolved(r, set, at)?;
        let mut layers = vec![(Rc::clone(&resolved), Serves::All)];
        layers.extend(defaults.iter().cloned());
        let view = View { set, layers };
        let own = |kind: Kind, p: P| set.get(at).is_some_and(|s| s.own(kind, p).is_some());
        let size =
            if set.get(at).is_some_and(|s| s.own(Kind::Text, P::FontSize).is_some()) { Some(res.font_size(r, set, at, base.size)) } else { None };
        let mut out = convert(r, &mut texts, &view, &own, size, base, family == Family::Paragraph)?;
        if family != Family::Paragraph {
            let above = res.parent_of(at);
            stop_trans::Styles { set, res: &mut *res, defaults }.put(r, &view, &own, above, &mut out)?;
        }
        out.tabs = r.tabs_from_the_edge(&view, set.get(at).and_then(|s| s.tabs.clone()))?;
        let mut sheet = Sheet { links: Links { line: Some(parent), fill: Some(parent), text: Some(parent) }, ..Sheet::default() };
        apply(r, &mut sheet, out)?;
        r.take_items(cost::STYLE_SHEET)?;
        let mut style_sheet = Style { id, name: Some(name), name_u: Some(name_u), sheet: Arc::new(sheet), ..Style::default() };
        // What the style holds that no cell reads, charged where the style was read; the lists behind it are shared. And the values it gives that its cells only
        // approximate, which carry the stamps of the cells just made.
        if let Some(odf) = set.get(at).and_then(|s| s.odf.as_deref()) {
            let mut data = odf.clone();
            let in_part = set.get(at).is_some_and(held::says_a_hatch_in_part);
            let kind = if in_part { view.value(r, Kind::Graphic, P::Fill) } else { None };
            held::for_sheet(r, &mut stamps, (set, at), (&style_sheet.sheet, kind), &mut data)?;
            spelling::hold(r, &style.spelled, &style_sheet.sheet, &mut data)?;
            style_sheet.ext.make_mut().odf = data;
        }
        built.push(style_sheet);
    }
    Ok(built)
}

/// Whether two conversions give the same tab stops: the same list. Styles that hold equal stops hold one list (`Reader::shared_tabs`, made
/// when a style is read), so equal lists are the same list and the answer is an identity: a shape-style pair reads no stop, however many
/// stops the styles hold (without it, a list of 2,048 stops is walked for each pair of two styles that hold equal ones).
pub(crate) fn same_tabs(a: Option<&Rc<[Tab]>>, b: Option<&Rc<[Tab]>>) -> bool {
    // Two conversions with no stops give none, whether or not they are called the same.
    matches!((a, b), (Some(a), Some(b)) if Rc::ptr_eq(a, b))
}

/// The cells of `list` that `other` does not hold with the same name and the same value (see [`props::same_cell`]).
///
/// The search visits at most as many entries of `other` as it holds, for each cell of `list`, and both lists are the cells one conversion
/// gave: at most one for each place in `props.rs` that pushes one (about 30 in a list), whatever the style states, so a crafted style cannot
/// make them long. The entries visited are counted ([`crate::ReadWork::cells_scanned`]).
fn keep(r: &mut Reader, list: Vec<(&'static str, Cell)>, other: &[(&'static str, Cell)]) -> Vec<(&'static str, Cell)> {
    list.into_iter()
        .filter(|(name, cell)| {
            let mut visited = 0;
            let same = other.iter().any(|(n, c)| {
                visited += 1;
                n == name && props::same_cell(r, cell, c)
            });
            r.cells_scanned(visited);
            !same
        })
        .collect()
}

/// The cells of `out` that differ from those of `against` (by name and place), for a shape's local cells: a cell equal to what its links
/// give is not written.
pub(crate) fn differing(r: &mut Reader, out: Out, against: &Out) -> Out {
    let direct = keep(r, out.direct, &against.direct);
    let paragraph = keep(r, out.paragraph, &against.paragraph);
    let character = keep(r, out.character, &against.character);
    // The gradient's stops: ten at most (`gradient.rs`), a colour and a place each.
    let stops = match (&out.stops, &against.stops) {
        (Some(a), Some(b))
            if a.len() == b.len() && a.iter().zip(b).all(|(x, y)| props::same_cell(r, &x.0, &y.0) && props::same_cell(r, &x.1, &y.1)) =>
        {
            None
        }
        _ => out.stops,
    };
    let tabs = if same_tabs(out.tabs.as_ref(), against.tabs.as_ref()) { None } else { out.tabs };
    Out {
        direct,
        paragraph,
        character,
        stops,
        stops_through: out.stops_through,
        stop_trans: out.stop_trans,
        tabs,
        other_ends: Vec::new(),
        said: SaidCells::default(),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/styling/sheets/tests.rs"]
mod tests;
