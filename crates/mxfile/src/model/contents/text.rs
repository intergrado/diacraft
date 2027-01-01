//! The text of a shape (S-R22 to S-R27): a label read by [`html`] becomes the shape's `Text`, the rows its markers name and the cells of its text block.
//!
//! * **The text** is the label's characters, a line feed between paragraphs and U+2028 inside them. Each format a run has is a `Character` row, numbered in the
//!   order the formats first come (row 0 is the cell's style), and each alignment, spacing and indent a `Paragraph` row; a marker (`cp`, `pp`) stands where a
//!   run or a paragraph changes row, so that a text that uses only row 0 has none.
//! * **The placeholders** are [`placeholders`](super::placeholders)'s; a field shows the text the engine's refresh would show, and a page count waits for
//!   [`fixups`](crate::model::passes::fixups).
//! * **The text block**: the margins, always written as the root style has 4 points, the alignment, the background and where the block is.
//! * **The budget.** This writer charges its pass over the runs and the parts it makes, and holds each new `Character` row to the memory of the model **before
//!   it is made**. Past 65,536 formats a run takes the row of the run before, and the label is counted (`drawio_label_format_dropped`).

mod emit;
mod header;
mod inset;
mod look;
mod parts;
mod room;
mod rows;
mod turn;

use emit::Emit;
pub(in crate::model) use header::Header;
use look::Look;
use parts::Parts;
use room::ParaKey;
use rows::Rows;
use std::hash::Hash;
use std::sync::Arc;
pub(in crate::model) use turn::Turn;

use diacraft_doc::{Cell as ModelCell, Cells, Row, Section, Text, TextPart, Value, root_text, round9};

use super::placeholders::Expander;
use crate::PaperScale;
use crate::error::DrawioError;
use crate::html::{self, Align, Options};
use crate::model::figures::outlines::{Family, Inset};
use crate::model::passes::kit::{self, Forms};
use crate::model::{Builder, PageFacts, ShapeOut, contents::data, passes::cost};
use crate::read::cells::{Cell, CellId};
use crate::report::{Reading, Unit, page_case};
use crate::style::{HAlign, Key, Paints, Style, VAlign};

/// The class words of the warnings of the text (M-WARN).
pub(crate) mod warn {
    /// A label that has placeholders that were copied, or left as written for want of a clock, a name or room.
    pub const PLACEHOLDER_FROZEN: &str = "drawio_placeholder_frozen";
    /// A label with more formats than a shape's text may name rows for: the runs past them have the format before.
    pub const LABEL_FORMAT_DROPPED: &str = "drawio_label_format_dropped";
}

/// The `User` row that holds an HTML label's own text (M-KEEP).
pub(in crate::model) const KEPT_LABEL_ROW: &str = "drawio_label";

/// Bold: bit 1 for Latin and East Asian letters, bit 16 for complex script.
const BOLD_BITS: u8 = 1 | 16;
/// Italic: bit 2 for Latin and East Asian letters, bit 32 for complex script.
const ITALIC_BITS: u8 = 2 | 32;

/// The farthest a margin sum goes, in px.
const MOST_MARGIN_PX: f64 = 10_000.0;

/// Where the text block of a shape is.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::model) enum Block {
    /// The shape's own box, `w` by `h` inches, its header when it is a swimlane or a table with one, and how far in from the sides of its frame an outline that has its label in a part
    /// of it has it (`inset`): this writer places the block, in the frame `turn` says.
    Own { w: f64, h: f64, header: Option<Header>, inset: Option<Inset>, turn: Turn },
    /// The text of a label cell that is a shape of its own: the connector pass gave the block its box, and the background is this writer's.
    Label,
    /// A connector's own text: the connector pass places the block and sets its background.
    Connector,
}

/// What a text is written from.
pub(in crate::model) struct TextIn<'a> {
    /// The cell whose label is the text.
    pub(in crate::model) cell: &'a Cell,
    pub(in crate::model) cid: CellId,
    /// The style the text's look is read from, and the colours it resolved to.
    pub(in crate::model) style: &'a Style,
    pub(in crate::model) paints: &'a Paints,
    pub(in crate::model) block: Block,
    /// The cell is the shape being made: the properties it has are the shape's rows.
    pub(in crate::model) own: bool,
}

/// The format of a run, as a row of `Character` holds it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CharKey {
    font: Arc<str>,
    /// The size in inches on paper, as bits.
    size: u64,
    /// Bold 1, italic 2, underline 4.
    bits: u8,
    strike: bool,
    /// 0, superscript 1, subscript 2.
    pos: u8,
    rgb: [u8; 3],
    /// The transparency, as bits.
    trans: u64,
}

/// The rows a label's runs and paragraphs name, for each run and each paragraph in order.
struct Plan {
    chars: Rows<CharKey>,
    paras: Rows<ParaKey>,
    /// The row of each run, over all paragraphs in order.
    crow: Vec<u32>,
    /// The row of each paragraph.
    prow: Vec<u32>,
    /// Some run had a format that no row was left for.
    dropped: bool,
}

fn valign(a: VAlign) -> u8 {
    match a {
        VAlign::Top => 0,
        VAlign::Middle => 1,
        VAlign::Bottom => 2,
    }
}

fn align_code(a: Align) -> u8 {
    match a {
        Align::Left => 0,
        Align::Center => 1,
        Align::Right => 2,
        Align::Justify => 3,
    }
}

/// A cell holding a size in inches as the model holds a font's size: shown in points.
fn points(inches: f64) -> ModelCell {
    ModelCell::number(inches).with_unit("PT")
}

/// The row of `Character` that holds `key`.
fn char_row(ix: usize, key: &CharKey) -> Arc<Row> {
    let hex = format!("#{:02X}{:02X}{:02X}", key.rgb[0], key.rgb[1], key.rgb[2]);
    let bold = if key.bits & 1 != 0 { BOLD_BITS } else { 0 };
    let italic = if key.bits & 2 != 0 { ITALIC_BITS } else { 0 };
    let bits = bold | italic | (key.bits & 4);
    let mut cells: Vec<(&str, ModelCell)> = vec![
        ("Font", ModelCell::text_constant(&key.font)),
        ("Size", points(f64::from_bits(key.size))),
        ("Style", ModelCell::number(f64::from(bits))),
        ("Color", ModelCell::text_constant(&hex)),
    ];
    if key.strike {
        cells.push(("Strikethru", ModelCell::number(1.0)));
    }
    if key.pos != 0 {
        cells.push(("Pos", ModelCell::number(f64::from(key.pos))));
    }
    let trans = f64::from_bits(key.trans);
    if trans > 0.0 {
        cells.push(("ColorTrans", ModelCell::number(trans)));
    }
    text_row(ix, "Character", cells)
}

/// The rows each run and paragraph of the label names. The rows so far are held to the memory of the model at each paragraph and each run.
fn plan(b: &Builder, reading: &mut Reading<'_>, label: &html::Label, look: &Look) -> Result<Plan, DrawioError> {
    let runs: usize = label.paras.iter().map(|p| p.runs.len()).sum();
    reading.charge(Unit::ModelItems, u64::try_from(runs.saturating_add(label.paras.len())).unwrap_or(u64::MAX))?;
    let mut plan = Plan {
        chars: Rows::new(look.base.clone()),
        paras: Rows::new(ParaKey::of_style(look.align, look.flags)),
        crow: Vec::new(),
        prow: Vec::new(),
        dropped: false,
    };
    plan.crow.try_reserve_exact(runs).map_err(|_| DrawioError::out_of_memory())?;
    plan.prow.try_reserve_exact(label.paras.len()).map_err(|_| DrawioError::out_of_memory())?;
    let mut last = 0u32;
    let held = |plan: &Plan| {
        let rows = plan.chars.list.len().saturating_add(plan.paras.list.len());
        let fits = b.tally.fits(rows.saturating_mul(cost::TEXT_ROW_BYTES));
        if fits { Ok(()) } else { Err(DrawioError::too_much_memory(b.tally.max())) }
    };
    for para in &label.paras {
        let key = ParaKey::of(para.align.map_or(look.align, align_code), para.direction.flags(), &para.space, look.paper);
        plan.prow.push(plan.paras.row(key).unwrap_or(0));
        // A paragraph with no letters may have a row of its own as well.
        held(&plan)?;
        for run in &para.runs {
            let row = match plan.chars.row(look.run(&run.fmt)) {
                Some(row) => row,
                None => {
                    plan.dropped = true;
                    last
                }
            };
            held(&plan)?;
            plan.crow.push(row);
            last = row;
        }
    }
    Ok(plan)
}

/// The label's parts: its characters and fields, with the markers where the row of a run or a paragraph changes.
fn emit<'a>(b: &mut Builder, reading: &mut Reading<'_>, label: &html::Label, plan: &Plan, mut out: Emit<'a>) -> Result<Emit<'a>, DrawioError> {
    let (multi_c, multi_p) = (plan.chars.list.len() > 1, plan.paras.list.len() > 1);
    let (mut cur_c, mut cur_p): (Option<u32>, Option<u32>) = (None, None);
    let mut at = 0usize;
    // Whether some paragraph before this one shows, and whether the letters made last are hidden ones.
    let (mut shown_before, mut in_hidden) = (false, false);
    for (pi, para) in label.paras.iter().enumerate() {
        // The marker of the first run, and the paragraph's: the run's first, as a `cp` comes before the `pp` that opens the same place.
        let first = plan.crow.get(at).copied().filter(|_| !para.runs.is_empty());
        // A paragraph of hidden letters alone has no line of its own: the line break before it is hidden with it, and so is the one after the hidden paragraphs that start a label.
        let shows = para.runs.is_empty() || para.runs.iter().any(|run| !html::draws_nothing(&run.fmt));
        if pi > 0 {
            let seen = shows && shown_before;
            // The break is on a row that fits it, so that a save knows a hidden one and a shown empty line keeps its height: that of the letters that hide the line, or row 0 after hidden ones.
            let row = if seen { in_hidden.then_some(0) } else { first.filter(|_| !shows) };
            if let Some(row) = row.filter(|row| multi_c && cur_c != Some(*row)) {
                out.parts.marker(TextPart::Cp(row));
                cur_c = Some(row);
            }
            if seen {
                out.parts.chars("\n");
            } else {
                out.parts.hidden("\n");
            }
        }
        shown_before |= shows;
        if multi_c && (pi == 0 || first.is_some()) {
            let want = first.unwrap_or(0);
            if cur_c != Some(want) {
                out.parts.marker(TextPart::Cp(want));
                cur_c = Some(want);
            }
        }
        let prow = plan.prow.get(pi).copied().unwrap_or(0);
        if multi_p && cur_p != Some(prow) {
            out.parts.marker(TextPart::Pp(prow));
            cur_p = Some(prow);
        }
        for (k, run) in para.runs.iter().enumerate() {
            let row = plan.crow.get(at).copied().unwrap_or(0);
            at += 1;
            if k > 0 && multi_c && cur_c != Some(row) {
                out.parts.marker(TextPart::Cp(row));
                cur_c = Some(row);
            }
            in_hidden = html::draws_nothing(&run.fmt);
            if in_hidden {
                out.parts.hidden(&run.text);
            } else {
                out.text(b, reading, &run.text)?;
            }
        }
    }
    Ok(out)
}

/// Writes the text of a shape and the rows it names, and the cells of its text block: nothing for a cell whose label is empty or reads as no text, but for a lane,
/// which keeps the look and the block of its heading.
///
/// # Errors
/// The work of the label or of its placeholders is past the read's budget, or the rows and parts do not fit in the memory of the model.
pub(in crate::model) fn write(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    out: &mut ShapeOut,
    facts: &PageFacts<'_>,
    input: TextIn<'_>,
) -> Result<(), DrawioError> {
    let TextIn { cell, cid, style, paints, block, own } = input;
    let own_lane = matches!(&block, Block::Own { header: Some(_), .. }) && Family::of(style.text(Key::Shape)) == Family::Swimlane;
    let Some(raw) = cell.label.as_deref().filter(|l| !l.is_empty()) else {
        if own_lane {
            write_lane_without_words(b, out, style, paints, facts.paper, block)?;
        }
        return Ok(());
    };
    let opts = Options { font_px: style.font_size(facts.paper), math: facts.text.math, cell: &cell.id, line_feeds_break: style.flag(Key::Nl2Br) };
    let shape = (facts.text.page_id, out.id);
    reading.text_of = Some(shape);
    let read = if style.html() { html::read_html(raw, &opts, reading) } else { html::read_plain(raw, &opts, reading) };
    reading.text_of = None;
    let mut label = read?;
    label.set_direction(style.text_direction());
    if style.html() && b.kept_labels.keeps(cid) {
        kit::user_row(&mut out.sheet, KEPT_LABEL_ROW, raw);
    }
    if label.is_empty() {
        if own_lane {
            write_lane_without_words(b, out, style, paints, facts.paper, block)?;
        }
        return Ok(());
    }
    label.keep_last_line(style.html() && !opts.line_feeds_break && raw.ends_with('\n'));
    let look = Look::of(style, paints, facts.paper);
    let plan = plan(b, reading, &label, &look)?;
    let props = std::mem::take(&mut out.props);
    let wants = cell.user.as_deref().is_some_and(|u| u.placeholders);
    let expander = wants.then(|| Expander::new(facts, (cell, cid), (own, true), reading.limits.max_label_bytes, reading.limits.max_placeholders));
    let made = emit(
        b,
        reading,
        &label,
        &plan,
        Emit { parts: Parts::default(), fields: Vec::new(), expander, props: &props, page: facts.text.page_id, shape: out.id },
    )?;
    let Emit { parts, fields, expander, .. } = made;
    if let Some(ex) = &expander {
        let name = &b.label;
        if ex.frozen {
            reading.note_lazy(warn::PLACEHOLDER_FROZEN, || page_case(name, &cell.id));
        }
        if ex.cut && reading.first_cut(Some(shape)) {
            reading.note_lazy(html::warn::LABEL_TOO_LONG, || page_case(name, &cell.id));
        }
    }
    if plan.dropped {
        let name = &b.label;
        reading.note_lazy(warn::LABEL_FORMAT_DROPPED, || page_case(name, &cell.id));
    }
    let parts = parts.finish();
    reading.charge(Unit::ModelItems, u64::try_from(parts.len()).unwrap_or(u64::MAX))?;
    b.tally.charge(cost::text_parts(&parts))?;
    out.text = Some(Arc::new(Text { parts, ..Text::default() }));
    sections(out, &plan, fields);
    if let Some(link) = label.link.take()
        && !out.sheet.sections.iter().any(|s| s.name.as_str() == "Hyperlink")
    {
        data::put_link(b, reading, out, facts, cell, (link, false))?;
    }
    block_cells(&mut b.forms(), &mut out.sheet.cells, (style, facts.paper), paints, block, &label)?;
    widen_for_indents(&mut b.forms(), &mut out.sheet.cells, &label, facts.paper)?;
    Ok(())
}

/// Writes the look and the text block of a lane that has no words: row 0 of `Character` and of `Paragraph`, the margins and the alignment, so that words typed into the lane later look
/// as draw.io shows them, and the heading's block.
fn write_lane_without_words(
    b: &mut Builder,
    out: &mut ShapeOut,
    style: &Style,
    paints: &Paints,
    paper: PaperScale,
    block: Block,
) -> Result<(), DrawioError> {
    let look = Look::of(style, paints, paper);
    let plan = Plan {
        chars: Rows::new(look.base.clone()),
        paras: Rows::new(ParaKey::of_style(look.align, look.flags)),
        crow: Vec::new(),
        prow: Vec::new(),
        dropped: false,
    };
    sections(out, &plan, Vec::new());
    block_cells(&mut b.forms(), &mut out.sheet.cells, (style, paper), paints, block, &html::Label::default())
}

/// The background of a connector's own label, which hides the line under the words: `default` is white. None is written too, white to a connector with no
/// cell. Words on a ground of their own, which [`write`] has put, keep it.
pub(in crate::model) fn line_ground(cells: &mut Cells, paints: &Paints) {
    if !cells.contains_key("TextBkgnd") {
        let ground = paints.label_background.map_or_else(|| ModelCell::number(0.0), |c| ModelCell::text_constant(&c.to_hex()));
        cells.put("TextBkgnd", ground);
    }
}

/// The row `ix` of the text section `section` with the cells of its format. **A row of `IX` 1 or more also states every cell the root states for the section** ([`root_text`]), as the rows the
/// engine and the `.odg` reader make hold every cell: in the model it inherits by `IX` through a style row that does not exist, so a program that reads the file would take a cell it
/// lacks (a `FontScale`, an `SpLine`) as the default of the cell's kind. Row 0 is left to the root's row 0.
fn text_row(ix: usize, section: &str, own: Vec<(&str, ModelCell)>) -> Arc<Row> {
    let rest: Vec<(&str, ModelCell)> = root_text::CELLS
        .iter()
        .filter(|c| ix > 0 && c.section == Some(section) && !own.iter().any(|(name, _)| *name == c.name))
        .map(|c| (c.name, ModelCell::constant(Value::from_text(c.value))))
        .collect();
    Row::indexed(u32::try_from(ix).unwrap_or(u32::MAX), None, own.into_iter().chain(rest).collect())
}

/// The sections of the rows the text names: `Character`, `Paragraph` and `Field`.
fn sections(out: &mut ShapeOut, plan: &Plan, fields: Vec<Arc<Row>>) {
    let mut characters = Section::new("Character", None);
    characters.rows.extend(plan.chars.list.iter().enumerate().map(|(ix, key)| char_row(ix, key)));
    out.sheet.sections.push(Arc::new(characters));
    let mut paragraphs = Section::new("Paragraph", None);
    paragraphs.rows.extend(plan.paras.list.iter().enumerate().map(|(ix, key)| text_row(ix, "Paragraph", key.cells())));
    out.sheet.sections.push(Arc::new(paragraphs));
    if !fields.is_empty() {
        let mut section = Section::new("Field", None);
        section.rows.extend(fields);
        out.sheet.sections.push(Arc::new(section));
    }
}

/// The cells of the text block that follow the style, its margins by the page's scale, and, for a shape's own box, where the block is. `TopMargin` holds
/// the top margin with the extra px of a label aligned to the top and the space above its first line, and `BottomMargin` the bottom margin with the space below its last, as DiaCraft draws
/// neither space in the paragraphs, and the ground of the words is over the style's.
fn block_cells(
    forms: &mut Forms<'_>,
    cells: &mut Cells,
    (style, paper): (&Style, PaperScale),
    paints: &Paints,
    block: Block,
    label: &html::Label,
) -> Result<(), DrawioError> {
    let m = style.margins();
    let above = label.paras.first().map_or(0.0, |p| p.space.before);
    let below = label.paras.last().map_or(0.0, |p| p.space.after);
    let held = |px: f64| px.clamp(-MOST_MARGIN_PX, MOST_MARGIN_PX);
    for (name, px) in
        [("LeftMargin", held(m.left)), ("RightMargin", held(m.right)), ("TopMargin", held(m.top + above)), ("BottomMargin", held(m.bottom + below))]
    {
        cells.put(name, ModelCell::inches(round9(paper.inches(px))));
    }
    cells.put("VerticalAlign", ModelCell::number(f64::from(valign(style.vertical_align()))));
    // A connector's own background is the connector pass's, which keeps the ground of the words.
    let styled = paints.label_background.filter(|_| block != Block::Connector).map(|c| (c.r, c.g, c.b, c.a));
    if let Some((r, g, b, a)) = label.ground.map(|c| (c.r, c.g, c.b, c.a)).or(styled) {
        cells.put("TextBkgnd", ModelCell::text_constant(&format!("#{r:02X}{g:02X}{b:02X}")));
        if a < 255 {
            cells.put("TextBkgndTrans", ModelCell::number(round9(1.0 - f64::from(a) / 255.0)));
        }
    }
    if style.flag(Key::NoLabel) {
        cells.put("HideText", ModelCell::number(1.0));
    }
    if let Block::Own { w, h, header, inset, turn } = block {
        own_block(forms, cells, style, (w, h), (header, inset.as_ref()), turn)?;
    }
    Ok(())
}

/// A label that does not wrap needs room for its indents, as its lines may not break: its `TxtWidth` has the largest `IndRight` of its paragraphs added to `TEXTWIDTH(TheText)`, which
/// counts the indents on the side the words begin at.
fn widen_for_indents(forms: &mut Forms<'_>, cells: &mut Cells, label: &html::Label, paper: PaperScale) -> Result<(), DrawioError> {
    const WIDTH: &str = "TEXTWIDTH(TheText)";
    let right = label.paras.iter().map(|p| p.space.right).fold(0.0, f64::max);
    let inches = round9(paper.inches(right));
    let Some(cell) = cells.get("TxtWidth").filter(|_| inches > 0.0) else { return Ok(()) };
    let Some(source) = cell.formula.text().filter(|source| source.contains(WIDTH)) else { return Ok(()) };
    let wide = source.replacen(WIDTH, &format!("{WIDTH}+{inches} IN"), 1);
    let value = cell.value.as_ref().and_then(Value::number).unwrap_or(0.0);
    let cell = forms.length(&wide, value)?;
    cells.put("TxtWidth", cell);
    Ok(())
}

/// Whether the label of a shape of `style` is in its box and is not turned: the text block is then the box's own and the cells of `own_block` that place it are the block of a shape that
/// has no place of its own for it (S-R50: a master's own text block shows for a library shape).
pub(in crate::model) fn label_in_box(style: &Style) -> bool {
    style.flag(Key::Horizontal) && style.vertical_label_position() == VAlign::Middle && style.label_position() == HAlign::Center
}

/// A pin of the text block as a formula of the frame's side `name` and its value: `share` is the place as a share of that side from the frame's lower left corner (0, a half, 1, one and a half or
/// minus a half, which is what the places of give). A pin at the corner is the plain number.
fn pin_cell(forms: &mut Forms<'_>, name: &str, share: f64, side: f64) -> Result<ModelCell, DrawioError> {
    let near = |to: f64| (share - to).abs() < 1e-9;
    let formula = if near(0.0) {
        return Ok(ModelCell::inches(0.0));
    } else if near(0.5) {
        format!("{name}*0.5")
    } else if near(1.0) {
        name.to_owned()
    } else if near(1.5) {
        format!("{name}*1.5")
    } else {
        format!("-{name}*0.5")
    };
    forms.length(&formula, share * side)
}

/// The text block of a shape's own box, in the frame `turn` says: the block is as it is in the cell's box on the page, so a flip of the frame does not move it
/// and a frame turned by `direction` carries it level.
fn own_block(
    forms: &mut Forms<'_>,
    cells: &mut Cells,
    style: &Style,
    (w, h): (f64, f64),
    (header, inset): (Option<Header>, Option<&Inset>),
    turn: Turn,
) -> Result<(), DrawioError> {
    let turned = !style.flag(Key::Horizontal);
    // The frame's own names for the cell's width and height, and its sides in inches.
    let (cell_w, cell_h) = if turn.swaps() { ("Height", "Width") } else { ("Width", "Height") };
    let (frame_w, frame_h) = if turn.swaps() { (h, w) } else { (w, h) };
    let (across_name, down_name, across, down) = if turned { (cell_h, cell_w, h, w) } else { (cell_w, cell_h, w, h) };
    let width = if style.wraps() { across_name.to_owned() } else { format!("MAX({across_name},TEXTWIDTH(TheText))") };
    let quarters = turn.text_quarters(turned);
    if quarters != 0 {
        cells.put("TxtAngle", ModelCell::angle(f64::from(quarters) * std::f64::consts::FRAC_PI_2));
    }
    if let Some(header) = header {
        return header::block(forms, cells, style, (w, h), header, turn.flip);
    }
    let (place_v, place_h) = (style.vertical_label_position(), style.label_position());
    let outside = place_v != VAlign::Middle || place_h != HAlign::Center;
    // draw.io bounds a label that is in its box alone. No shape whose frame is turned has such bounds.
    if let Some(inset) = inset.filter(|_| !outside && turn.quarters == 0) {
        return inset::block(forms, cells, style, (w, h), inset, turn.flip);
    }
    if outside || turned || turn.swaps() || !style.wraps() {
        cells.put("TxtWidth", forms.length(&width, across)?);
    }
    if outside || turned || turn.swaps() {
        cells.put("TxtHeight", forms.length(down_name, down)?);
    }
    if outside {
        let right = match place_h {
            HAlign::Left => -1.0,
            HAlign::Center => 0.0,
            HAlign::Right => 1.0,
        };
        let down_by = match place_v {
            VAlign::Top => -1.0,
            VAlign::Middle => 0.0,
            VAlign::Bottom => 1.0,
        };
        let (x, y) = turn.pin((right, down_by));
        cells.put("TxtPinX", pin_cell(forms, "Width", x, frame_w)?);
        cells.put("TxtPinY", pin_cell(forms, "Height", y, frame_h)?);
        // A block that is as wide as its text grows away from the side the text is aligned to: its own pin is where a block of the shape's size would have it. A flip of x
        // mirrors the block with the shape, so the pin that is a side's then is the other's.
        let own = match style.align() {
            HAlign::Left if !style.wraps() && !turn.flip.0 => format!("{across_name}*0.5"),
            HAlign::Right if !style.wraps() && turn.flip.0 => format!("{across_name}*0.5"),
            HAlign::Left | HAlign::Right if !style.wraps() => format!("TxtWidth-{across_name}*0.5"),
            _ => "TxtWidth*0.5".to_owned(),
        };
        cells.put("TxtLocPinX", forms.length(&own, across * 0.5)?);
        cells.put("TxtLocPinY", forms.length("TxtHeight*0.5", down * 0.5)?);
    } else if !turned && !style.wraps() {
        // A block that is as wide as its text is placed as the label is aligned: its left edge on the box's left edge, its right edge on the right, or the middle on the middle.
        let right = match style.align() {
            HAlign::Left => -0.5,
            HAlign::Right => 0.5,
            HAlign::Center => return Ok(()),
        };
        let (x, y) = turn.pin((right, 0.0));
        // The middle of a side is where the block is without a pin of its own.
        for (name, share, side, cell) in [("Width", x, frame_w, "TxtPinX"), ("Height", y, frame_h, "TxtPinY")] {
            if (share - 0.5).abs() > 1e-9 {
                cells.put(cell, pin_cell(forms, name, share, side)?);
            }
        }
        // The block's own pin is a place of the block: a flip of x mirrors the block with the shape, so it takes the other edge of the block (the pin on the shape, above, is carried
        // by the frame's flips already).
        cells.put("TxtLocPinX", if (right < 0.0) == turn.flip.0 { forms.length("TxtWidth", w)? } else { ModelCell::inches(0.0) });
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/contents/text/tests.rs"]
mod tests;
