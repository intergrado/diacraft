//! Shapes: the second pass over a page's cells, children before their parents, makes each vertex a [`Shape`] of the model.
//!
//! * **Its frame** is in its group's frame ([`groups`]); a group has no flip cells, as its outline is mirrored. **Its look** is
//!   [`fill`], [`outlines`] and [`protect`], and **a picture** is [`images`]'s.
//! * **A turned annotation** (S-R57) has its frame turned by its `direction` ([`Turned`]), kept in `User.drawio_turned`; its box stays where it is.
//! * **A hidden cell** is kept hidden, unless it is a child of a container that was folded.
//! * **A group** is drawn behind its members (`DisplayMode` 1), its words with it: a label's are under its picture where they overlap.
//! * **A stand-in** (S-R13, M-KEEP): a shape the table does not name is the box, counted by its name (`drawio_shape_approximated`), with its name, its icon and
//!   the values a save needs kept in `User` rows. The effects that have no place are counted, and the shape is drawn plain.
//! * **Every library shape** keeps the settings that the reader does not read ([`library::Params`], M-KEEP).
//!
//! Each shape is charged to the model after it is made, before the next is begun: the read passes its budget of memory by one shape at the most.

mod cx;
mod dark_stand_in;
mod end_rows;
mod turned;

use cx::Cx;
use std::sync::Arc;
pub(in crate::model) use turned::Turned;

use diacraft_doc::{Cell as DocCell, Links, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, round9};

use super::kit;
use super::walk::Place;
use crate::error::DrawioError;
use crate::model::connectors::perimeter;
use crate::model::connectors::points::{self, Added, Posed};
use crate::model::contents::text::{self, Block, TextIn, Turn};
use crate::model::drawing::groups::{self, Frame};
use crate::model::figures::fill::{self, Opts};
use crate::model::figures::library::{
    self, ANCHOR_ROW, DIRECTION_ROW, MARK_MASTER, MARK_POINTS, MARK_STANDARD_POINTS, MARK_TEXT, MARK_TEXT_INSIDE, MARK_TEXT_OWN, TURNED_ROW,
};
use crate::model::figures::outlines::table;
use crate::model::figures::outlines::{self, Box2, Family, Marks, Mockup, Parts, Reach};
use crate::model::{Builder, PageFacts, ShapeOut, contents::data, figures::images, figures::protect, figures::stencil, passes::cost};
use crate::read::cells::{Cell, CellId};
use crate::read::decode::keep_char;
use crate::read::geom::PX_PER_IN;
use crate::report::{Reading, Unit};
use crate::style::keys::parse_flag;
use crate::style::{Colour, Direction, Key, Paints, Style};

/// Every shape is linked to the root style, as the shapes of real files are, so that the look it does not set is read from it (a shape with no link reads none).
pub(in crate::model) const ROOT_LINKS: Links = Links { line: Some(0), fill: Some(0), text: Some(0) };

/// The most characters of a shape's name that a `User` row keeps.
const KEPT_NAME_CHARS: usize = 256;

/// What a shape is made from.
pub(in crate::model) struct Input<'a> {
    pub(in crate::model) cell: &'a Cell,
    /// The front cell of the group, whose label is its text; `None` for any other shape.
    pub(in crate::model) words: Option<&'a Cell>,
    /// The cell's place in the page's list.
    pub(in crate::model) cid: CellId,
    pub(in crate::model) style: &'a Style,
    /// The style of the cell itself, which places its connection points: `style`, but for a group with a front cell.
    pub(in crate::model) own: &'a Style,
    pub(in crate::model) paints: Paints,
    pub(in crate::model) place: Place,
    /// The group whose frame the shape is measured in, with its box and turn; `None` for a shape on the page.
    pub(in crate::model) parent: Option<Frame>,
    /// The members the shape holds, built already.
    pub(in crate::model) members: Vec<Arc<Shape>>,
    /// Whether any child of the shape is a connector: a connector is a member, so the shape is a group.
    pub(in crate::model) connectors: bool,
    /// The connection points the connectors of the page add to the shape, for the fixed ends that name a place it has no row at.
    pub(in crate::model) added: Vec<Added>,
    /// `PinX` and `PinY` of a figure on a connector, which stand in place of the pin its box gives; `None` for any other shape.
    pub(in crate::model) figure: Option<(DocCell, DocCell)>,
}

impl Builder {
    /// Makes the shape of `input` (M-GEO, M-FILL, M-PROTECT), charges it and its place to the model, and gives it.
    pub(in crate::model) fn make_shape(
        &mut self,
        reading: &mut Reading<'_>,
        input: Input<'_>,
        page: &PageFacts<'_>,
    ) -> Result<Arc<Shape>, DrawioError> {
        let Input { cell, words, cid, style, own, paints, place, parent, mut members, connectors, added, figure } = input;
        let inner = !members.is_empty() || connectors;
        let picture = images::plan(self, reading, cell, style, page.defs)?;
        // A picture shape that holds nothing is the picture itself; any other cell with a picture is a group of itself and the picture.
        let whole = picture.is_some() && !inner && Family::of(style.text(Key::Shape)) == Family::Image;
        let group = inner || (picture.is_some() && !whole);
        // A hidden front cell hides the outline and the text of its group, and not the group's members.
        let hidden = page.hidden_sole_layer || place.hidden || words.is_some_and(|front| !front.visible);
        let turned = Turned::of(style, group);
        let posed = Posed::of(own, group);
        let cx = Cx { cell, cid, style, paints, place, parent, page, group, hidden, turned, posed, figure };
        let mut out = ShapeOut::new(place.id);
        self.frame(&mut out.sheet, &cx)?;
        if group {
            // draw.io draws a cell and its label, then what it holds over them, but for a front cell; a group whose sheet says nothing draws its own figure over its members.
            out.sheet.cells.put("DisplayMode", DocCell::number(if words.is_some() { 2.0 } else { 1.0 }));
        }
        if page.layered {
            out.sheet.cells.put("LayerMember", DocCell::text_constant(&place.layer.to_string()));
        }
        let stands_in = self.look(reading, &mut out.sheet, &cx)?;
        self.connection_points(reading, &mut out.sheet, &cx, &added)?;
        if turned.is_none() && !own.flag(Key::AnchorPointDirection) && own.direction() != Direction::East {
            kit::user_row(&mut out.sheet, ANCHOR_ROW, "0");
        }
        protect::write(&mut out.sheet, style);
        if hidden {
            out.sheet.cells.put("HideText", DocCell::number(1.0));
        }
        self.count_effects(style);
        self.keep_label_border(&mut out.sheet, &cx.paints);
        if cx.figure.is_some() {
            // By which a save knows it and writes it under its connector.
            kit::user_row(&mut out.sheet, "drawio_edge_figure", "1");
        }
        // The data, then the picture, whose address joins the data's link, and the text, whose fields read the rows the data made.
        data::write(self, reading, &mut out, page, (cell, cid))?;
        if let Some(picture) = picture {
            let size = (round9(place.rect.width / PX_PER_IN), round9(place.rect.height / PX_PER_IN));
            let how = images::Placing { whole, hidden, layer: page.layered.then_some(place.layer) };
            images::apply(self, reading, &mut out, images::Placement(picture, style, size, how), &mut members)?;
        }
        self.write_text(reading, &mut out, page, &cx, (words.unwrap_or(cell), cid))?;
        // The hidden label of a group that only says what a member says names its data for other programs: the words are the member's.
        if group && words.is_none() && style.flag(Key::NoLabel) && out.text.as_deref().is_some_and(|own| said_by_one(own, &members)) {
            out.text = None;
        }
        if stands_in {
            // After the text: light words on a dark fill keep it.
            dark_stand_in::open_up(&mut out, &cx);
        }
        // With a label or without: a person may type one later.
        out.whole_words = style.keeps_words_whole();
        self.charge_sheet(reading, &mut out, members.len(), false)?;
        let kind = match (&out.foreign, group) {
            (Some(_), _) => ShapeType::Foreign,
            (None, true) => ShapeType::Group,
            (None, false) => ShapeType::Shape,
        };
        Ok(Arc::new(Shape {
            kind,
            sheet: Arc::new(out.sheet),
            text: out.text,
            foreign: out.foreign,
            children: ShapeList::from_vec(members),
            ..Shape::new(out.id)
        }))
    }

    /// The text of the shape (M-TEXT), the label of `cell`: its own box is the text block, or the header of a swimlane, or the part of an outline draw.io lays its label out in.
    fn write_text(
        &mut self,
        reading: &mut Reading<'_>,
        out: &mut ShapeOut,
        page: &PageFacts<'_>,
        cx: &Cx<'_>,
        (cell, cid): (&Cell, CellId),
    ) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let header = text::Header::of(cx.style, cx.direction(), cx.group);
        let inset = outlines::label_inset(Family::of(cx.style.text(Key::Shape)), &cx.outline(false), cx.style.group_flip(cx.group));
        // The label is placed in the cell's box, in the frame the box is turned and mirrored into.
        let turn = Turn { quarters: cx.turned.map_or(0, Turned::quarters), flip: cx.flips() };
        let block = Block::Own { w: round9(rect.width / PX_PER_IN), h: round9(rect.height / PX_PER_IN), header, inset, turn };
        text::write(self, reading, out, page, TextIn { cell, cid, style: cx.style, paints: &cx.paints, block, own: true })
    }

    /// The `Connection` section: the four standard rows, or a row for each point of `points`, or none, and the rows the connectors add. A shape of more rows than the model's budget
    /// has room for is refused before its rows are made.
    fn connection_points(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>, added: &[Added]) -> Result<(), DrawioError> {
        let base = stencil::base(self, reading, cx.style, cx.cell.connectable, cx.posed)?;
        let rows = base.count().saturating_add(added.len());
        if rows == 0 {
            return Ok(());
        }
        // A `points` list is read in one pass over its text, which is charged; its rows are checked against the budget before they are made.
        let text_len = cx.style.text(Key::Points).map_or(0, str::len);
        reading.charge(Unit::StyleBytes, u64::try_from(text_len).unwrap_or(u64::MAX))?;
        if !self.tally.fits(rows.saturating_mul(cost::POINT_ROW_BYTES)) {
            return Err(DrawioError::too_much_memory(self.tally.max()));
        }
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        if let Some(mut section) = points::section(&mut self.forms(), &base, added, w, h)? {
            if Family::of(cx.style.text(Key::Shape)) == Family::Lifeline {
                let stem = perimeter::outline(Family::Lifeline, cx.style, frame_w, frame_h, cx.style.group_flip(cx.group));
                points::free_on_stem(&mut section, base.count(), &stem, (w, h));
            }
            sheet.sections.push(section);
        }
        Ok(())
    }

    /// The frame cells: the size, the pin and the turn.
    fn frame(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<(), DrawioError> {
        let rect = cx.place.rect;
        let (frame_w, frame_h) = cx.frame_px();
        let (w, h) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (pin_x, pin_y) = cx.figure.clone().unwrap_or_else(|| {
            let (x, y) = match &cx.parent {
                Some(group) => groups::member_pin(group, &rect),
                None => groups::page_pin(cx.page.layout.origin, cx.page.layout.height, &rect),
            };
            (DocCell::inches(x), DocCell::inches(y))
        });
        sheet.cells.put("Width", DocCell::inches(w));
        sheet.cells.put("Height", DocCell::inches(h));
        sheet.cells.put("LocPinX", self.forms().length("Width*0.5", w * 0.5)?);
        sheet.cells.put("LocPinY", self.forms().length("Height*0.5", h * 0.5)?);
        sheet.cells.put("PinX", pin_x);
        sheet.cells.put("PinY", pin_y);
        // A member's turn is its own less its group's; a turn the other way on the model's y-up page.
        let turn = cx.place.rotation - cx.parent.map_or(0.0, |g| g.rotation);
        match cx.turned {
            // The direction's turn is added to the file's, and `Angle` is held as a turned frame's is.
            Some(turned) => {
                let total = held(-(turn + turned.degrees()));
                if total != 0.0 && total.is_finite() {
                    sheet.cells.put("Angle", DocCell::angle(total.to_radians()));
                }
            }
            None if turn != 0.0 && turn.is_finite() => {
                sheet.cells.put("Angle", DocCell::angle((-turn).to_radians()));
            }
            None => {}
        }
        // A group's flips are in its outline.
        let (flip_x, flip_y) = cx.flips();
        for (on, name) in [(flip_x, "FlipX"), (flip_y, "FlipY")] {
            if on {
                sheet.cells.put(name, DocCell::number(1.0));
            }
        }
        Ok(())
    }

    /// Fill, line and shadow, the outline and the corner of the shape (M-GEO, M-FILL). Says whether the shape is S-R13's stand-in.
    fn look(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>) -> Result<bool, DrawioError> {
        let style = cx.style;
        // A library shape that a `figure` row of the key table draws is that outline, and no stand-in.
        let figure = figure_of(style, cx.group);
        let family = figure.map_or_else(|| stencil::family(self, style), |(_, family)| family);
        // A library shape that draw.io draws itself keeps its `perimeter` with its values, but for a `none`, which takes the key away.
        if !figure.is_some_and(|(row, _)| row.is_own_outline() && style.is_set(Key::Perimeter)) {
            end_rows::keep_perimeter(sheet, style, family, cx.direction());
        }
        let opts = Opts { page_shadow: cx.page.shadow, dot: family == Family::Waypoint, paper: cx.page.paper };
        let parts = Parts::of(family, &cx.outline(false), cx.paints);
        let paints = parts.map_or(cx.paints, |parts| parts.paints);
        // A pen's stroke is filled with its line color, so that it is solid (S-R33).
        let paints = if style.flag(Key::LineShape) { Paints { fill: cx.paints.stroke, gradient: None, ..paints } } else { paints };
        let look = fill::write(sheet, style, &paints, opts);
        let (frame_w, frame_h) = cx.frame_px();
        let (w_in, h_in) = (round9(frame_w / PX_PER_IN), round9(frame_h / PX_PER_IN));
        let (paths, drawn_as) = self.paths(reading, cx, family, parts, look)?;
        // A `transparent` shape and a form mock-up's anchor have no path and keep their names all the same.
        if paths.is_empty() && !matches!(family, Family::Own(_) | Family::Mockup(Mockup::Anchor)) {
            return Ok(false);
        }
        let marks = Marks { hidden: cx.hidden };
        let size = Box2 { w: w_in, h: h_in, quarter: matches!(cx.direction(), Direction::South | Direction::North) };
        sheet.sections.extend(outlines::sections(&mut self.forms(), &paths, size, marks)?);
        // A table's title or body that is filled alone has the round corners in its rows.
        let in_rows = style.text(Key::Shape) == Some("table") && parts.is_some_and(|parts| parts.reach != Reach::Whole);
        if !in_rows && let Some(rounding) = outlines::rounding(&mut self.forms(), drawn_as, &cx.outline(false), (w_in, h_in))? {
            sheet.cells.put("Rounding", rounding);
        }
        let mut stands_in = false;
        if family == Family::Stand {
            stands_in = self.stand_in(sheet, cx);
        } else if style.text(Key::Shape) == Some("tableRow") {
            // Drawn as a partial rectangle, and saved back as a table's row (M-KEEP), with the title it has of its own.
            keep_names(sheet, style);
            if let Some(size) = style.num(Key::StartSize).filter(|size| *size > 0.0) {
                let side = if style.flag(Key::Horizontal) { "" } else { ";horizontal=0" };
                kit::user_row(sheet, "drawio_row", &format!("startSize={size}{side}"));
            }
        } else if style.text(Key::Shape) == Some("table") {
            // Drawn with its lines, and saved back as a table.
            keep_names(sheet, style);
            let header = text::Header::of(style, cx.direction(), cx.group);
            let kept = table::kept(reading, cx.page.text.graph, cx.cid, style, header, look.line)?;
            if !kept.is_empty() {
                kit::user_row(sheet, "drawio_table", &kept);
            }
        } else if family == Family::Swimlane && style.header_size().max(0.0) == 0.0 {
            // A lane with no header is all body, a plain box in outline, so a save needs its name beside the cells.
            kit::user_row(sheet, "drawio_lane", "startSize=0");
        } else if let Some((row, _)) = figure {
            // Drawn, and saved back under its name.
            keep_names(sheet, style);
            if row.is_own_outline() {
                self.own_outline(reading, sheet, cx, (row.key, family));
            } else {
                self.drawn.add(row.key);
                keep_direction(sheet, style);
            }
        }
        self.keep_params(reading, sheet, cx, look.marks)?;
        Ok(stands_in)
    }

    /// Keeps the settings of a library shape that the reader does not read, for a save (M-KEEP): they are no keys that were not read, since the open loses nothing of them. A shape with one that
    /// may not be kept is counted once.
    fn keep_params(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>, marks: bool) -> Result<(), DrawioError> {
        let style = cx.style;
        let Some(name) = style.text(Key::Shape).filter(|name| library::is_library_shape(name)) else { return Ok(()) };
        reading.charge(Unit::StyleBytes, style.text_bytes())?;
        let params = library::Params::of(name, style.pairs(), marks);
        if params.has_lost() {
            let label = &self.label;
            reading.note_lazy(crate::model::warn::PARAMS_NOT_KEPT, || crate::report::page_case(label, &cx.cell.id));
        }
        if let Some(text) = params.text() {
            self.styles.keep(style, params.iter().map(|(key, _)| key));
            kit::user_row(sheet, library::PARAMS_ROW, &text);
        }
        Ok(())
    }

    /// Keeps what a save needs of an outline of its own name, `name`, beside its name: the values that drew it and its `direction` (M-KEEP). The walls, doors and stairs of a floor
    /// plan are drawn library shapes and are counted as such; the form mock-ups are too. The others are no shape of DiaCraft's and are in no count of library shapes, but for a
    /// lifeline whose head is not drawn; and a lifeline whose stem draw.io draws otherwise is counted (M-WARN).
    fn own_outline(&mut self, reading: &mut Reading<'_>, sheet: &mut Sheet, cx: &Cx<'_>, (name, family): (&'static str, Family)) {
        let style = cx.style;
        if matches!(family, Family::Floor(_) | Family::Mockup(_)) {
            self.drawn.add(name);
        }
        if let Some(values) = library::box_values(name, |key| outline_value(style, key)) {
            kit::user_row(sheet, library::VALUES_ROW, &values);
        }
        keep_direction(sheet, style);
        if family != Family::Lifeline {
            return;
        }
        if !outlines::lifeline_head_is_drawn(style) {
            self.approx.add(name);
        }
        if outlines::lifeline_stem_is_plain(&cx.outline(false), cx.paints.stroke) {
            let label = &self.label;
            reading.note_lazy(crate::model::warn::LIFELINE_STEM_PLAIN, || crate::report::page_case(label, &cx.cell.id));
        }
    }

    /// The paths of the shape: the table's for its name or its stencil's (M-STENCIL), the box for a stand-in, a picture's frame and a stencil that cannot be drawn; none for a group that draws nothing, which has
    /// no `Geometry` section. A lane, a table or a frame whose body has a colour of its own loses it, and says so. Beside them, the family whose corners the outline has: a
    /// stencil that cannot be drawn is the default shape (S-R14), which `rounded=1` rounds as a stand-in's box.
    fn paths(
        &mut self,
        reading: &mut Reading<'_>,
        cx: &Cx<'_>,
        family: Family,
        parts: Option<Parts>,
        look: fill::Look,
    ) -> Result<(Vec<outlines::Path>, Family), DrawioError> {
        let style = cx.style;
        let (frame_w, frame_h) = cx.frame_px();
        let frame = family == Family::UmlFrame;
        let body_filled = parts.map_or_else(
            || frame && cx.paints.swimlane_fill.is_some() && cx.paints.swimlane_fill == cx.paints.fill,
            |parts| parts.reach != Reach::Title,
        );
        if parts.map_or(frame && cx.paints.swimlane_fill.is_some() && !body_filled, |parts| parts.lost) {
            let label = &self.label;
            reading.note_lazy(crate::model::warn::SWIMLANE_FILL_DROPPED, || crate::report::page_case(label, &cx.cell.id));
        }
        let ctx = cx.outline(body_filled);
        let flip = style.group_flip(cx.group);
        let drawn = if family == Family::Stencil { stencil::outline(self, reading, cx.cell, &ctx, flip)? } else { None };
        let drawn_as = if family == Family::Stencil && drawn.is_none() { Family::Stand } else { family };
        let mut paths = drawn.unwrap_or_else(|| outlines::paths(family, &ctx, flip));
        if let Some(parts) = parts {
            paths = outlines::reached(paths, family, &ctx, flip, parts.reach);
        }
        // A group whose style removes fill and line draws nothing: it has no Geometry section.
        if cx.group && family == Family::Box && !look.fill && !look.line {
            return Ok((Vec::new(), drawn_as));
        }
        // A table's lines are its own, not its rows'.
        if style.text(Key::Shape) == Some("table") && look.line {
            let header = text::Header::of(style, cx.direction(), cx.group);
            if let Some(lines) = table::lines(reading, cx.page.text.graph, cx.cid, style, header, (frame_w, frame_h))? {
                if !self.tally.fits(lines.segs.len().saturating_mul(cost::OUTLINE_ROW_BYTES)) {
                    return Err(DrawioError::too_much_memory(self.tally.max()));
                }
                paths.push(lines);
            }
        }
        Ok((paths, drawn_as))
    }

    /// Keeps the name of a stand-in beside it (M-KEEP) and counts it (S-R13). A library shape that has a `master` row of the key table ([`library`]) and meets S-R50's conditions is marked
    /// for the engine's step after the read, which makes it an instance of the row's master (S-R50): it is counted as drawn, not as a stand-in, and keeps the same `User` rows, with the
    /// marks that step reads (transient: it removes them). Says whether it stays a stand-in.
    fn stand_in(&mut self, sheet: &mut Sheet, cx: &Cx<'_>) -> bool {
        let style = cx.style;
        let Some(name) = style.text(Key::Shape) else { return false };
        // A figure on a connector stays the stand-in: no master takes its place.
        let mapped = library_row(style, cx.group || cx.figure.is_some()).filter(|row| row.kind == library::Kind::Master);
        match mapped {
            Some(row) => self.drawn.add(row.key),
            None => self.approx.add(name),
        }
        keep_names(sheet, style);
        // A frame turned by `direction` keeps the word, so that a save says it again.
        if let Some(turned) = cx.turned {
            kit::user_row(sheet, TURNED_ROW, turned.word());
        }
        // What a save needs of the style beside the name: of a block arrow, a BPMN or a C4 shape, what drew it. One drawn as a master keeps it too, for the box it stays when the open
        // has no room for the master.
        let kept = kept_rows(style, name, cx.turned.is_some());
        for (row, values) in &kept {
            kit::user_row(sheet, row, values);
        }
        if kept.is_empty() && mapped.is_none() && cx.turned.is_none() {
            keep_direction(sheet, style);
        }
        if let Some(row) = mapped {
            kit::user_row(sheet, MARK_MASTER, row.target);
            let rows = match points::Base::of(style, cx.cell.connectable) {
                points::Base::Standard => MARK_STANDARD_POINTS.to_owned(),
                other => other.count().to_string(),
            };
            kit::user_row(sheet, MARK_POINTS, &rows);
            kit::user_row(sheet, MARK_TEXT, if text::label_in_box(style) { MARK_TEXT_INSIDE } else { MARK_TEXT_OWN });
            // An icon of the Kubernetes palette that draws no words opens in the master's form without them.
            if name == library::KUBERNETES_ICON && !style.own_value(library::LABEL_KEY).is_some_and(parse_flag) {
                kit::user_row(sheet, library::MARK_UNLABELLED, "1");
            }
        }
        mapped.is_none()
    }

    /// Keeps the shape name of a connector that is not draw.io's own `connector` (M-KEEP, S-R13), and the colour its style fills it with. One that is not `drawn` as draw.io draws it is a
    /// plain connector: it is counted, and the widths a save needs are kept in a `User` row too.
    pub(in crate::model) fn keep_connector_shape(&mut self, sheet: &mut Sheet, style: &Style, fill: Option<Colour>, drawn: bool) {
        end_rows::keep_spacing(sheet, style);
        let Some(name) = style.text(Key::Shape).filter(|name| *name != "connector") else { return };
        kit::user_row(sheet, "drawio_shape", &kept(name));
        if !drawn {
            self.approx.add(name);
        }
        if let Some(values) = library::connector_values(|key| style.own_value(key).filter(|_| !drawn)) {
            kit::user_row(sheet, library::ARROW_VALUES_ROW, &values);
        }
        if let Some(fill) = fill.filter(|_| style.is_set(Key::FillColor)) {
            sheet.cells.put("FillForegnd", DocCell::text_constant(&fill.to_hex()));
        }
    }

    /// Keeps the border round a cell's own label, which is not drawn (M-KEEP): counted as a key of the style that is not read, and kept as `#RRGGBB` for a save.
    pub(in crate::model) fn keep_label_border(&mut self, sheet: &mut Sheet, paints: &Paints) {
        let Some(border) = paints.label_border.filter(|colour| colour.a > 0) else { return };
        self.unkept_borders = self.unkept_borders.saturating_add(1);
        kit::user_row(sheet, "drawio_label_border", &format!("#{:02X}{:02X}{:02X}", border.r, border.g, border.b));
    }

    /// Counts each effect key a cell turns on.
    fn count_effects(&mut self, style: &Style) {
        for (slot, key) in self.effects.iter_mut().zip([Key::Glass, Key::Sketch, Key::Comic, Key::Rough]) {
            if style.flag(key) {
                *slot = slot.saturating_add(1);
            }
        }
    }
}

/// Whether one of `members` holds the characters of `words`, and no others.
fn said_by_one(words: &Text, members: &[Arc<Shape>]) -> bool {
    let said = |text: &Text| {
        let chars: String = text
            .parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(chars) => Some(&**chars),
                TextPart::Fld { text, .. } => Some(&**text),
                _ => None,
            })
            .collect();
        chars.trim_end_matches('\n').to_owned()
    };
    let words = said(words);
    !words.is_empty() && members.iter().any(|member| member.text.as_deref().is_some_and(|text| said(text) == words))
}

/// The word of a `direction` that turns a shape in draw.io; `None` for `east`, which turns nothing.
fn turned_word(direction: Direction) -> Option<&'static str> {
    match direction {
        Direction::East => None,
        Direction::South => Some("south"),
        Direction::West => Some("west"),
        Direction::North => Some("north"),
    }
}

/// Keeps the `direction` of `style` that turns the shape in draw.io, for a save (M-KEEP).
fn keep_direction(sheet: &mut Sheet, style: &Style) {
    if let Some(word) = turned_word(style.direction()) {
        kit::user_row(sheet, DIRECTION_ROW, word);
    }
}

/// An angle in degrees held to above −180 and up to 180, the way a frame's `Angle` is held when a direction turns it.
fn held(degrees: f64) -> f64 {
    let turn = degrees.rem_euclid(360.0);
    if turn > 180.0 { turn - 360.0 } else { turn }
}

/// `text` as a `User` row keeps it: at most [`KEPT_NAME_CHARS`] characters, none that XML cannot hold.
fn kept(text: &str) -> String {
    text.chars().take(KEPT_NAME_CHARS).filter(|c| keep_char(*c)).collect()
}

/// The icon a style names by `resIcon`, `prIcon` or `grIcon`, with the key that names it.
fn icon_of(style: &Style) -> Option<(Key, &str)> {
    [Key::ResIcon, Key::PrIcon, Key::GrIcon].into_iter().find_map(|key| style.text(key).map(|icon| (key, icon)))
}

/// Keeps the draw.io name of a library shape beside its cells (M-KEEP): `User.drawio_shape`, and the icon that names it with the key that held it.
fn keep_names(sheet: &mut Sheet, style: &Style) {
    let Some(name) = style.text(Key::Shape) else { return };
    kit::user_row(sheet, "drawio_shape", &kept(name));
    if let Some((key, icon)) = icon_of(style) {
        kit::user_row(sheet, "drawio_icon", &kept(icon));
        kit::user_row(sheet, "drawio_icon_key", key.name());
    }
}

/// What a save needs of the style of the library shape `name` beside it (M-KEEP), each with its `User` row: a block arrow's `direction`, `dy` and `notch`, and the values that drew a BPMN
/// or C4 shape. `turned` says that the frame's `direction` is kept in [`TURNED_ROW`], so that it is held once.
fn kept_rows(style: &Style, name: &str, turned: bool) -> Vec<(&'static str, String)> {
    let arrow = library::arrow_values(name, |key| library_value(style, key)).map(|values| (library::ARROW_VALUES_ROW, values));
    let drew = library::box_values(name, |key| box_value(style, key).filter(|_| !(turned && key == "direction")));
    arrow.into_iter().chain(drew.map(|values| (library::VALUES_ROW, values))).collect()
}

/// The row of the key table that the vertex of `style` is drawn by, or `None` (S-R50): its shape, with the icon it names if any, has a row whose condition the
/// style's values meet (a row with none asks that `direction` not turn the shape inside its box), and the cell holds no picture and no member (`group`), unless the row is one of
/// draw.io's own outlines ([`library::Row::is_own_outline`]): a group has that outline too, since its members lie over it.
fn library_row(style: &Style, group: bool) -> Option<&'static library::Row> {
    if style.text(Key::Image).is_some() {
        return None;
    }
    let row = library::choose(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon), |name| library_value(style, name))?;
    (!group || row.is_own_outline()).then_some(row)
}

/// What the style of a library shape gives the key `name`, of those that choose its master or draw it (`direction`, `dy`, `notch`, `outline`, `symbol`, `bpmnShapeType`).
fn library_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        // As the reader reads it: a word that is none of the four turns nothing.
        "direction" => style.text(Key::Direction),
        // The older form of a BPMN gateway is chosen by `outline=none`: the word is a value of its own.
        "outline" => style.written_value(name),
        _ => style.own_value(name),
    }
}

/// What a shape keeps of the key `name` for the save: as [`library_value`], but a `none` as it was written.
fn box_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        "direction" => style.text(Key::Direction),
        _ => style.written_value(name),
    }
}

/// What an outline that draw.io draws itself keeps of the key `name` for the save: the style's own value, and the `perimeter` that the style resolves to, which a named style gives too (an
/// older cloud begins with `ellipse`, a name the save does not write), unless it is the box's, which every shape has by default.
fn outline_value<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    match name {
        "perimeter" => style.text(Key::Perimeter).filter(|perimeter| *perimeter != "rectanglePerimeter"),
        _ => style.own_value(name),
    }
}

/// The `figure` row that draws the vertex of `style`, and the family of the outline it names. The reader draws such a vertex as that family throughout: its
/// outline, and the outline a connector's end is moved to.
pub(in crate::model) fn figure_of(style: &Style, group: bool) -> Option<(&'static library::Row, Family)> {
    // A name with no `figure` row is left at once: this runs for each end of a connector too, and a name whose master the style's values choose costs a walk of the style.
    library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.kind == library::Kind::Figure)?;
    let row = library_row(style, group).filter(|row| row.kind == library::Kind::Figure)?;
    let family = Family::of(Some(row.target));
    (family != Family::Stand).then_some((row, family))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/shapes/tests.rs"]
mod tests;
