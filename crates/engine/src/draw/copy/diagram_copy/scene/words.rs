//! The text of a shape as DiaCraft lays it out, for a scene's text element.

use diacraft_doc::{CellAddr, RowKey, Shape, ShapeRef, Source, TextPart, first_rows};
use diacraft_render::{design_mark, is_handwritten, is_sketch_paper};
use std::sync::Arc;

use diacraft_scenejson::write::{Align, HANDWRITING_FACE, Ink, VerticalAlign, Words, family_name, has_family};
use diacraft_scenejson::{WIDTH_OF_THE_WORDS, WIDTH_OF_THE_WORDS_WITHIN};
use diacraft_text::{BlockFormat, CharFormat, Line, ParaFormat, Run, ShownText, lay_out};

use super::{Item, Mapper, PX};
use crate::draw::diagram_copy::shape::Node;
use crate::draw::diagram_copy::text::DEFAULT_FACE;
use crate::draw::read::Pose;
use crate::draw::shown_parts_with;
use crate::draw::text_block::{text_block_axes, text_block_in_frame};

/// The line spacing a drawing has where nothing says one.
const USUAL_SPACING: f64 = -1.2;
/// What a text's width is given above its widest line, px.
const HAIR: f64 = 1e-6;
/// How far, px, a text block may stand from the middle of its shape, or past its box, and still be the shape's own.
const NEAR: f64 = 1.0;

/// A text to write, and where its lines stand on the page.
pub(super) struct Laid {
    pub words: Words,
    /// The middle of the box round its lines.
    pub centre: [f64; 2],
    /// The turn of its lines, clockwise as a person sees it.
    pub angle: f64,
    /// Whether it has a format a scene has no place for.
    lost: bool,
    fields: usize,
}

/// How far the block of words of a text opened from a scene reaches past its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// As far as its words.
    Open,
    /// To the allowance over the width of its shape, where they are broken.
    Within,
}

impl<'d> Mapper<'_, 'd> {
    /// Whether the shape shows any text, as far as its characters say.
    pub(super) fn shows_text(&self, node: &Node) -> bool {
        !self.flag(node, "HideText")
            && shown_parts_with(self.reader.worked(), node.at()).iter().any(|part| match part {
                TextPart::Chars(chars) => !chars.trim().is_empty(),
                TextPart::Fld { .. } => true,
                _ => false,
            })
    }

    /// The text the shape shows, laid out. `None` for none.
    pub(super) fn text(&mut self, item: &Item<'d>) -> Option<Laid> {
        let node = &item.node;
        if !self.shows_text(node) {
            return None;
        }
        let page = self.sheets.get(item.sheet)?.page.id;
        let made = self.renderer.shape_text_at(self.reader.doc(), page, node.at())?;
        let shown = ShownText::new(&made.runs);
        let lines = &made.laid.lines;
        let (first, last) = (lines.first()?, lines.last()?);
        let original = shown.of(first.chars.start..last.chars.end);
        if original.trim().is_empty() {
            return None;
        }
        let run = made.runs.iter().find(|run| !run.text.trim().is_empty()).or_else(|| made.runs.first())?;
        let size = run.char.size;
        // Letters of no size are not drawn.
        if size.is_nan() || size <= 0.0 {
            return None;
        }
        let (words_lost, align) = formats(&made.runs, run);
        let left = lines.iter().map(|line| line.x).fold(f64::INFINITY, f64::min);
        let right = lines.iter().map(|line| line.x + line.width).fold(f64::NEG_INFINITY, f64::max);
        let (top, bottom) = (first.top.max(last.top), first.bottom.min(last.bottom));
        let sheet = node.sheet();
        // The letters of a text go the way their block runs, whatever mirrors the shape.
        let [o, x, y] = text_block_axes(self.reader.resolver(), self.reader.worked(), &sheet, node.frame_flips(self.reader))
            .map(|p| self.px(item.sheet, node.to_page(self.reader, p)));
        let scale = self.sheets.get(item.sheet).map_or(1.0, |of| of.scale);
        let (across, up) = ((left + right) / 2.0 * scale, (top + bottom) / 2.0 * scale);
        let on_page = |n: usize| o[n] + across * (x[n] - o[n]) + up * (y[n] - o[n]);
        let face = if self.writes_by_hand(page, node) {
            HANDWRITING_FACE.to_owned()
        } else if run.char.font.trim().is_empty() {
            DEFAULT_FACE.to_owned()
        } else {
            run.char.font.clone()
        };
        let text = laid_out(&shown, lines);
        // A text in a face that the file names another is as wide as it is in that one too, or the file opens with its lines broken again.
        let other = widest_in(&text, &run.char, family_name(&face)) * PX;
        let words = Words {
            text,
            original: original.to_owned(),
            size: size * PX,
            face,
            align,
            vertical: match self.vertical_align(node) {
                1 => VerticalAlign::Middle,
                2 => VerticalAlign::Bottom,
                _ => VerticalAlign::Top,
            },
            line_height: if self.reader.doc().line_measure.is_font() { Some(first.height / size) } else { self.line_height(node, &run.para, size) },
            // A hair more than the widest line: the reader adds the same advances again, and a sum that differs in its last digits must still fit.
            width: (lines.iter().map(|line| line.width).fold(0.0, f64::max) * PX).max(other) + HAIR,
            box_width: None,
            fixed_width: false,
            ink: Ink { colour: run.char.color, transparency: run.char.transparency },
        };
        let lost = words_lost || self.flag(node, "TextDirection") || made.laid.background.is_some();
        Some(Laid { words, centre: [on_page(0), on_page(1)], angle: (x[1] - o[1]).atan2(x[0] - o[0]), lost, fields: self.fields(node) })
    }

    /// The text of the shape of `item` as its element is written, and where a free one stands; `free` for a text that is an element on its own. A text opened from a
    /// scene has a block that grows with its words. While its lines are unbroken its element keeps the width of the shape, so that a save gives the width
    /// of the file back, and stands at the sides of the shape; a free one whose block stops at the allowance keeps `autoResize` false. A block that grows with no
    /// bound is also what stencils and readers of other formats make of a label that does not wrap, so it counts for a free text only. Any other text is as wide as
    /// its lines and stands where they do.
    pub(super) fn as_written(&self, item: &Item<'d>, laid: &Laid, free: bool) -> (Words, [f64; 2]) {
        let mut words = laid.words.clone();
        let place = self.place(item.sheet, &item.node);
        let Some(reach) = reach_of(item.shape).filter(|reach| (free || *reach == Reach::Within) && is_level(laid.angle - place.angle)) else {
            return (words, laid.centre);
        };
        words.fixed_width = reach == Reach::Within;
        if words.fixed_width && words.text != words.original {
            return (words, laid.centre);
        }
        words.box_width = Some(place.width);
        let (sin, cos) = laid.angle.sin_cos();
        let [across, down] = [place.x + place.width / 2.0 - laid.centre[0], place.y + place.height / 2.0 - laid.centre[1]];
        let along = across * cos + down * sin;
        (words, [laid.centre[0] + along * cos, laid.centre[1] + along * sin])
    }

    /// Whether the words of the shape of `node` on the page `page` are drawn in the handwriting face: the page is handwritten, and the shape is no
    /// part of a page design's ground nor of the Sketch Paper, which keep their face.
    fn writes_by_hand(&self, page: u32, node: &Node) -> bool {
        is_handwritten(self.reader.doc(), page) && !self.keeps_its_face(node)
    }

    /// Whether the shape of `node`, or a group it is in, is a ground or a piece of the Sketch Paper.
    fn keeps_its_face(&self, node: &Node) -> bool {
        let at = node.at();
        let kept = |depth: usize| {
            let Some(path) = at.path.get(..depth) else { return false };
            let shape = self.reader.resolver().shape(&ShapeRef { owner: at.owner, path: path.to_vec() });
            shape.and_then(|shape| design_mark(&shape.sheet)).is_some_and(|mark| mark.starts_with("ground:") || is_sketch_paper(mark))
        };
        (1..=at.path.len()).any(kept)
    }

    /// Counts what the text `laid` of the shape of `item` loses.
    pub(super) fn text_losses(&mut self, item: &Item<'d>, laid: &Laid) {
        if laid.lost {
            self.count("excalidraw_write_text_format_dropped", item.shape);
        }
        if !has_family(&laid.words.face) {
            self.written.note_name("excalidraw_write_font_substituted", &laid.words.face);
        }
        for _ in 0..laid.fields {
            self.count("excalidraw_write_field_as_text", item.shape);
        }
    }

    /// Whether the text block of a shape is one that a box element places its text in: in the middle of the shape, level with it and no larger than it.
    pub(super) fn block_is_the_shapes(&self, sheet: usize, node: &Node) -> bool {
        let (reader, at) = (self.reader, node.sheet());
        let (flip_x, flip_y) = node.frame_flips(reader);
        let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
        let corners =
            text_block_in_frame(reader.resolver(), reader.worked(), &at, &frame, (false, false)).map(|p| self.px(sheet, node.to_page(reader, p)));
        let [low, along, high, up] = corners;
        let place = self.place(sheet, node);
        let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
        let (wide, tall) = (side(low, along), side(low, up));
        let middle = [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0];
        let [x, y, _] = text_block_axes(reader.resolver(), reader.worked(), &at, (flip_x, flip_y)).map(|p| self.px(sheet, node.to_page(reader, p)));
        let turn = (y[1] - x[1]).atan2(y[0] - x[0]);
        side(middle, [place.x + place.width / 2.0, place.y + place.height / 2.0]) <= NEAR
            && is_level(turn - place.angle)
            && wide <= place.width + NEAR
            && tall <= place.height + NEAR
    }

    #[expect(clippy::cast_possible_truncation, reason = "the vertical alignment cell is a whole number cell, cast toward zero")]
    fn vertical_align(&self, node: &Node) -> i64 {
        let sheet = node.sheet();
        let addr = CellAddr::direct("VerticalAlign");
        if self.reader.is_set(&sheet, &addr) { self.reader.addr_number(&sheet, &addr) as i64 } else { 1 }
    }

    /// The height of a line in letter sizes, in a drawing that measures its lines by the size of the letters. `None` where neither the shape nor its master says a spacing: a text with a single space between its lines has its family's own.
    fn line_height(&self, node: &Node, para: &ParaFormat, size: f64) -> Option<f64> {
        let spacing = para.sp_line;
        if spacing == USUAL_SPACING && !self.says_a_spacing(node) {
            return None;
        }
        Some(if spacing < 0.0 {
            -spacing
        } else if spacing > 0.0 && size > 0.0 {
            spacing / size
        } else {
            1.0
        })
    }

    fn says_a_spacing(&self, node: &Node) -> bool {
        let (_, first) = first_rows(&shown_parts_with(self.reader.worked(), node.at()));
        let addr = CellAddr::in_row("Paragraph", None, RowKey::Ix(first), "SpLine");
        let found = self.reader.resolver().resolve(&node.sheet(), &addr);
        found.is_some_and(|found| found.value.cell.is_some() && matches!(found.value.source, Source::Local | Source::Master(_)))
    }

    fn fields(&self, node: &Node) -> usize {
        shown_parts_with(self.reader.worked(), node.at()).iter().filter(|part| matches!(part, TextPart::Fld { .. })).count()
    }
}

/// How far the block of words of `shape` reaches, for one held at the middle or one side of the shape; `None` for any other block.
fn reach_of(shape: &Shape) -> Option<Reach> {
    let [width, pin, own] = ["TxtWidth", "TxtPinX", "TxtLocPinX"].map(|name| shape.sheet.cell(name).and_then(|cell| cell.formula.text()));
    let side = pin.and_then(|f| f.strip_prefix("Width*"));
    let held = side.is_some_and(|side| ["0", "0.5", "1"].contains(&side)) && own.and_then(|f| f.strip_prefix("TxtWidth*")) == side;
    match width? {
        WIDTH_OF_THE_WORDS if held => Some(Reach::Open),
        WIDTH_OF_THE_WORDS_WITHIN if held => Some(Reach::Within),
        _ => None,
    }
}

/// How wide the widest of the lines of `text` is, paper inches, in the letters of `char` in the family `family`.
fn widest_in(text: &str, char: &CharFormat, family: &str) -> f64 {
    let fonts = crate::measure::renderer_fonts();
    // The letters as the drawing has them, and as the file opens them: in the family alone, at the size.
    let own = Arc::new(CharFormat { font: family.to_owned(), ..char.clone() });
    let opened = Arc::new(CharFormat { font: family.to_owned(), size: char.size, ..CharFormat::default() });
    let para = Arc::new(ParaFormat::default());
    let widest = |line: &str| {
        [&own, &opened]
            .into_iter()
            .flat_map(|char| lay_out(&[Run::new(line, Arc::clone(char), Arc::clone(&para))], &BlockFormat::default(), None, &fonts).lines)
            .map(|line| line.width)
            .fold(0.0, f64::max)
    };
    text.split('\n').map(widest).fold(0.0, f64::max)
}

/// Whether a turn, radians, is none.
pub(super) fn is_level(turn: f64) -> bool {
    const LEVEL: f64 = 1e-3;
    let turn = turn.rem_euclid(std::f64::consts::TAU);
    turn < LEVEL || std::f64::consts::TAU - turn < LEVEL
}

/// The lines between line feeds. A line that was broken to fit its block ends at its last letter, or at the hyphen drawn where it was cut at a soft hyphen.
fn laid_out(shown: &ShownText, lines: &[Line]) -> String {
    let mut out = String::new();
    for (at, line) in lines.iter().enumerate() {
        let text = shown.of(line.chars.clone());
        let Some(next) = lines.get(at + 1) else {
            out.push_str(text);
            break;
        };
        let broken_to_fit = !shown.of(line.chars.end..next.chars.start).contains('\n');
        out.push_str(if broken_to_fit { text.trim_end() } else { text });
        if line.hyphenated {
            out.push('-');
        }
        out.push('\n');
    }
    out
}

/// Whether the runs have a format beside the size, the colour and the face of the run `first`, and where its lines stand across the block.
fn formats(runs: &[Run], first: &Run) -> (bool, Align) {
    let para = &first.para;
    let plain = |run: &Run| {
        let c = &run.char;
        c.style == 0
            && c.pos == 0
            && (c.scale - 1.0).abs() < 1e-9
            && c.letterspace == 0.0
            && !(c.double_underline || c.overline || c.strikethrough || c.double_strikethrough)
            && (&c.font, c.size, c.color, c.transparency) == (&first.char.font, first.char.size, first.char.color, first.char.transparency)
            && plain_paragraph(&run.para)
            && (run.para.halign, run.para.flags, run.para.sp_line) == (para.halign, para.flags, para.sp_line)
            && !run.text.contains('\t')
    };
    let lost = !runs.iter().filter(|run| !run.text.trim_matches(['\n', '\u{2028}']).is_empty()).all(plain);
    let right_to_left = para.flags == 1;
    let align = match para.halign {
        0 | 3 | 4 | 6..=8 if right_to_left => Align::Right,
        0 | 3 | 4 | 6..=8 => Align::Left,
        2 if right_to_left => Align::Left,
        2 => Align::Right,
        _ => Align::Center,
    };
    (lost || matches!(para.halign, 3 | 4 | 6..=8), align)
}

/// Whether a paragraph has no indent, no space round it and no bullet.
fn plain_paragraph(para: &ParaFormat) -> bool {
    [para.ind_first, para.ind_left, para.ind_right, para.sp_before, para.sp_after].iter().all(|n| *n == 0.0) && para.bullet == 0
}
