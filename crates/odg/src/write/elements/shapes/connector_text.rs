//! A new connector written as its `draw:connector` element.

mod route_type;
mod text_area;
mod unseen_line;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Sheet, SheetRef, connector_block};

use crate::ext::connects::EndGlue;
use crate::ext::native::{Display, Native};
use crate::ext::payload;
use crate::read::styling::words::Holder;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::elements::own;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs, route_of_type, type_agrees};
use crate::write::splice::shapes::route;
use crate::write::styling::stylemap::Op;

use super::Parents;
use super::args::ConnectorText;
use super::native_style::native_style_tiled;
use super::word_block::say_down;
use super::{
    CONNECTOR_CELLS, Editor, Element, NewWrote, Targets, TierCtx, WordsIn, WriteError, is_drawn_line_outline, is_fixed_figure, is_own_figure,
    is_plain_line, refuse, standard_comes_back, static_name,
};

/// How far a point of a route may be from the file's grid, in its steps of 0.01 mm, and still read back within the check's billionth of an inch: 4E-10 inch.
const GRID_SLACK: f64 = 1e-6;

/// What writing one connector carries from phase to phase.
struct Connector<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    connects: &'a [&'a diacraft_doc::Connect],
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    targets: Targets<'a>,
    parents: Parents,
    kept_body: String,
    kept_before: String,
    alt: (String, String),
    asread: Option<AsRead>,
    draw_type: Option<String>,
    own: Option<Vec<route::Seg>>,
    route: Option<(f64, f64)>,
    ends: [(f64, f64); 2],
    file_route: Option<Vec<(String, String)>>,
    no_path: bool,
    unseen: bool,
    segs: Vec<route::Seg>,
    hops: bool,
    path: String,
    view_box: String,
    paragraphs: String,
    holds_text: bool,
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    ops: Vec<Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    glued: [Option<EndGlue>; 2],
    /// The glue points the ends name.
    named: [Option<u32>; 2],
    layer_text: Option<String>,
    layer_row: Option<u32>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    graphic: Option<String>,
    paragraph: Option<String>,
    tag: String,
    wrote: Vec<(Ns, &'static str)>,
}

impl<'a, 'e, 'w, 't> Connector<'a, 'e, 'w, 't> {
    fn start(ed: &'a mut Editor<'e, 'w>, args: ConnectorText<'a, 't>) -> Result<Connector<'a, 'e, 'w, 't>, WriteError> {
        let ConnectorText { n, diff, pfx, connects, id, z, tc, targets } = args;
        let sheet = &*n.shape.sheet;
        crate::write::splice::names_are_writable(&n.shape)?;
        let parents = ed.parents_of(sheet)?;
        let kept_body = std::mem::take(&mut ed.kept.body);
        let kept_before = std::mem::take(&mut ed.kept.before);
        let alt = std::mem::take(&mut ed.kept.alt);
        let asread = ed.kept.read.take();
        Ok(Connector {
            ed,
            n,
            diff,
            pfx,
            connects,
            id,
            z,
            tc,
            targets,
            parents,
            kept_body,
            kept_before,
            alt,
            asread,
            draw_type: None,
            own: None,
            route: None,
            ends: [(0.0, 0.0); 2],
            file_route: None,
            no_path: false,
            unseen: false,
            segs: Vec::new(),
            hops: false,
            path: String::new(),
            view_box: String::new(),
            paragraphs: String::new(),
            holds_text: false,
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            ops: Vec::new(),
            style_names: Vec::new(),
            display: None,
            glued: [None; 2],
            named: [None; 2],
            layer_text: None,
            layer_row: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            graphic: None,
            paragraph: None,
            tag: String::new(),
            wrote: Vec::new(),
        })
    }

    /// **A route kind the standard's three types cannot say** (a kind of the VSDX application's own, any pair of the two cells that is no `standard`, `line` or `curve`) is written as the default type (it was
    /// refused, and `file.check_compatibility` gave the same refusal), and one that follows the page as the type of what that draws ([`route_type::drawn_kind`]): the reader makes a kind of the
    /// type, and the cells that say the kind the connector has ride in DiaCraft's data ([`Native::route`]), so that it reads back with them. The type the file wrote is written as written, while it
    /// says what the cells say (an edit of the cells wins, and the type is written from them).
    fn route_type(&mut self) {
        let sheet = &*self.n.shape.sheet;
        let kind = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let page = if let Owner::Page(id) = self.n.at.owner { self.ed.resolver.page(id) } else { None };
        let of_page = |name: &str| page.and_then(|page| page.sheet.cell(name)?.value.as_ref()?.number());
        let drawn = |own: &str, page: &str| route_type::drawn_kind(kind(own), of_page(page));
        let draw_type = route_type::type_of(drawn("ShapeRouteStyle", "RouteStyle"), drawn("ConLineRouteExt", "LineRouteExt")).map(str::to_owned);
        self.draw_type = match self.asread.as_ref().and_then(|r| r.conn_type.as_ref()) {
            Some(held) if type_agrees(held.as_deref(), (kind("ShapeRouteStyle"), kind("ConLineRouteExt"))) => held.clone(),
            _ => draw_type,
        };
    }

    /// **A segment of a geometry of its own that is glued is a connector of the type `line`** (the Comm-link between two shapes): another program routes a connector by its type and
    /// keeps no path of the file's (`svg:d`), so `line` is the one that draws what the figure runs along, the straight line between the glue points (`standard` and `lines` would bend it, `curve`
    /// too), and it keeps the end glued when a shape moves. The points of the figure are the path all the same (the standard asks it of a producer), and its geometry, the cells and the master ride
    /// in DiaCraft's data: a read of the file gives the zigzag back as it was, to the last digit, and not the path's, in hundredths of a millimetre. (A connector draws no fill: an area's outline is
    /// its path as it is, and the area rides in DiaCraft's data with the rest of the geometry.) So is one whose outline this writer does not say, a spline of other weights for one. **So is a fixed figure whose geometry is the plain line between its ends** (an arrow
    /// of the Extras, glued, was a `standard` connector, which another program routes in right angles): its route cells are the fixed geometry's, which a reroute leaves alone, and the straight line
    /// between the glue points is what it draws. A drawn line that is glued is straight between its glue points too (the glued bullet): another program routes a connector of no type in right
    /// angles. So is the plain line that the reader makes of a `draw:line` where no route is set on it: the shape has no route cell and DiaCraft does not route it ([`Self::is_unrouted_line`]). **A line that
    /// DiaCraft routes is no figure of its own**, though its rows are a route with corners and it holds no route cell ([`Self::is_routed`]): another program bends it too.
    fn own_route(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let own = self.ed.own_route(self.n)?.map(|outline| outline.segs);
        // (An outline along a route is a figure, though its connector is routed.)
        let figure = is_own_figure(sheet) && (connector_block::has_outline(sheet) || !self.is_routed());
        if figure || is_fixed_figure(sheet) || is_drawn_line_outline(sheet) || self.is_unrouted_line() {
            self.draw_type = Some("line".to_owned());
        }
        self.own = own;
        Ok(())
    }

    /// Whether the shape is the plain line between its ends ([`is_plain_line`]) that no one routes. What a person or a file set as a route wins: a route cell on the line, or a line that DiaCraft routes
    /// ([`Self::is_routed`]).
    fn is_unrouted_line(&self) -> bool {
        let sheet = &*self.n.shape.sheet;
        sheet.cell("ShapeRouteStyle").is_none() && sheet.cell("ConLineRouteExt").is_none() && is_plain_line(sheet) && !self.is_routed()
    }

    /// Whether DiaCraft routes the shape as a connector: it holds the route marker, or an `ObjType`, its own or its master's, with the flag 2, routable, and not 4, neither, which outranks it.
    /// (`connector.add` gives the marker and 2, and no route cell.)
    fn is_routed(&self) -> bool {
        let found = self.ed.resolver.resolve(&SheetRef::Shape(self.n.at.clone()), &CellAddr::direct("ObjType"));
        is_marked(&self.n.shape.sheet) || found.and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(says_routable)
    }

    /// The cells the reader makes of the type that is written, which the model's are carried against.
    fn route_cells(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        self.route = Some(route_of_type(self.draw_type.as_deref()));
        self.ends = own::ends(sheet, &self.n.outer).ok_or(WriteError::Unsupported("a new connector whose ends are not numbers"))?;
        Ok(())
    }

    /// **A route with line jumps is written without them** (a new connector that crossed another, as connectors glued to a flipped shape often do, was refused): the file's path has
    /// no place for a hop and LibreOffice draws none, so the path is the route's corners, and the rows the session has (the hops) are tier 2, which DiaCraft reads back. **A curved route**
    /// (`NURBSTo` rows) is written as the cubics it is, and its rows are tier 2 as a hop's are. **A route of any other rows** (an arc, a rounded corner, a spline, rows in shares of the frame) is written as the
    /// one line it draws ([`route::path_of_other_rows`]), its rows tier 2 too. **So are the rows of a connector in a frame of its own** (a VSDX connector's, upright and as wide as its run), which the reader does not
    /// give back: its path is where the frame puts them on the page. **One that draws more than one line is written with no path**: its ends and its glue are in the file, its rows are tier 2, and the
    /// save says that another program draws a line of its own ([`crate::SaveNote::PathNotWritten`]). **One that draws no line at all** has no path either, and its style says that it has no line
    /// ([`unseen_line`]), so that another program draws none. **The route the file held is written as it was** while the rows are as they were read and the ends are where the file had them; a
    /// connector the file wrote no path for, whose rows are still the straight line the reader makes of it, is written with none. **So is one that still has the route it was opened with**, for
    /// the open makes it again, while its ends are where the file had them and the same ones are glued: an end that lost its shape would open with the route of a free end. **A plain line that no one routes always has its
    /// path** ([`Self::is_unrouted_line`]): DiaCraft routes a connector with no path when it opens the file, and this one is to stay straight.
    fn route_path(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let read = self.asread.as_ref().filter(|r| self.ed.ends_as_read(r, self.ends));
        let glued_then = read.and_then(|r| r.routed_open);
        let opens_so = glued_then == Some([true, false].map(|begin| self.is_glued(begin)));
        let file_route: Option<Vec<(String, String)>> = read.filter(|_| glued_then.is_none() || opens_so).and_then(|r| r.route.clone());
        let no_path = opens_so || self.asread.as_ref().is_some_and(|r| !r.route_held) && is_plain_line(sheet) && !self.is_unrouted_line();
        self.no_path = no_path;
        if file_route.is_some() || no_path {
            self.file_route = file_route;
            return Ok(());
        }
        if route::draws_no_line(sheet) {
            (self.no_path, self.hops, self.unseen) = (true, true, true);
            return Ok(());
        }
        let steps = &mut self.ed.work.cells_compared;
        let outer = &self.n.outer;
        let (segs, hops) = match self.own.clone() {
            Some(figure) => (figure, false),
            None => match route::of(sheet, outer) {
                Some(segs) => (segs, !route::rows_read_back(sheet)),
                None => (route::path_of_other_rows(sheet, outer, steps).unwrap_or_default(), true),
            },
        };
        match route::text(&segs, self.diff.height) {
            Some((path, view_box)) => {
                self.segs = segs;
                self.hops = hops;
                self.path = path;
                self.view_box = view_box;
            }
            None => {
                self.no_path = true;
                self.hops = true;
                self.ed.notes.push(crate::SaveNote::PathNotWritten { page: self.diff.page_at, shape: self.n.shape.id });
            }
        }
        Ok(())
    }

    /// Whether the begin, or the end, of the connector is glued to a shape.
    fn is_glued(&self, begin: bool) -> bool {
        self.connects.iter().any(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == begin))
    }

    fn text(&mut self) -> Result<(), WriteError> {
        let (paragraphs, holds_text, read, plain, text_native) = self.ed.line_paragraphs(self.n, self.pfx, self.asread.as_ref())?;
        self.paragraphs = paragraphs;
        self.holds_text = holds_text;
        self.read = read;
        self.plain = plain;
        self.text_native = text_native;
        Ok(())
    }

    fn style(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let look = crate::write::styling::shadow::shown(&self.ed.resolver, &self.n.at, sheet);
        let tile = self.ed.worn_tile(self.n, sheet);
        let (_, mut ops, mut style_names) = native_style_tiled(&look, &CONNECTOR_CELLS, self.asread.is_some(), tile);
        self.ed.work.older_boxes.fit(&mut ops);
        crate::write::styling::held::graphic_ops_said(&self.n.shape, false, &mut ops, &mut style_names);
        crate::write::styling::line_ends::follow_the_line(
            &self.ed.resolver,
            &diacraft_doc::SheetRef::Shape(self.n.at.clone()),
            sheet,
            &mut ops,
            &self.ed.work.older_boxes,
        );
        crate::ext::native::gradient::say_solid(&mut ops, &self.ed.resolver, &diacraft_doc::SheetRef::Shape(self.n.at.clone()), sheet);
        let mut ops = if self.asread.is_some() || self.ed.work.model_path { self.ed.in_cell_units(ops, sheet) } else { ops };
        let mut display = crate::write::styling::fx::display_of(sheet, &ops, self.asread.is_some());
        crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        super::shown_style::say_opaque(sheet, tile, &mut display);
        self.ed.say_cap(self.n, (self.asread.is_some(), false, &style_names), &mut ops, &mut display);
        if self.unseen {
            unseen_line::say_none(sheet, &mut ops, &mut style_names, &mut display);
        }
        self.ed.say_what_is_read(self.n, &ops, &mut style_names, &mut display)?;
        if self.holds_text {
            self.text_area(&mut ops, &mut style_names, &mut display)?;
        }
        if self.asread.is_none() {
            say_down(sheet, (&mut ops, &mut style_names));
        }
        self.ed.say_block(self.n, WordsIn::line(Holder::Connector, self.asread.as_ref(), &self.plain), &mut ops, &mut display)?;
        self.ops = ops;
        self.style_names = style_names;
        self.display = Some(display);
        Ok(())
    }

    fn glued_ends(&mut self) {
        let (_, _, free) = self.targets;
        let glued_end = |begin: bool| {
            self.connects
                .iter()
                .filter(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == begin))
                .find(|c| c.to_part.is_some_and(|part| part != 3 && !free(c.to_sheet, part)))
                .map(|c| EndGlue::of(c))
        };
        self.glued = [glued_end(true), glued_end(false)];
    }

    fn layer(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let layer = self.diff.layers.of_new(self.n);
        let (layer_text, layer_row) = match &self.asread {
            Some(r) => self.ed.read_layer(r.layer_as_read(), sheet, &self.diff.layers)?,
            None => (Some(layer.name.clone()), layer.row),
        };
        self.layer_text = layer_text;
        self.layer_row = layer_row;
        Ok(())
    }

    fn native(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let format = self.ed.format_written(self.diff, self.n, &self.plain, self.text_native);
        let native = Native {
            alt: Some((self.alt.0.as_str(), self.alt.1.as_str())),
            frame: crate::ext::native::Frame::OneD,
            style: &self.style_names,
            display: self.display.as_ref(),
            // (The figure's own rows are carried: the reader makes rows of the path, which is in a coarser unit. So are a drawn line's, whose rows are formulas that no path says.)
            // (So are the rows of a route that a read of the path does not give back: `route_comes_back`.)
            geometry: !self.hops && self.own.is_none() && !is_drawn_line_outline(sheet) && self.route_comes_back(sheet),
            outline_sections: 1,
            picture: false,
            connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_comes_back(sheet),
            connector: true,
            route: self.route,
            glued: self.glued,
            text: &self.plain,
            text_native: self.text_native,
            format,
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
            name: self.n.shape.name_u.as_deref(),
            layer: self.layer_row,
            outline: None,
            object: false,
        };
        let (mut tier2, mut dia) = self.ed.extension_of(self.n, &native, self.tc)?;
        if let Some(path) = self.path_stamp() {
            crate::ext::tier3::stamp_encoded(&mut tier2, &mut dia, path);
        }
        self.tier2 = tier2;
        self.dia = dia;
        Ok(())
    }

    /// The stamp of the path the element is written with, for the rows carried beside it: the file's own route held as it was, or the route written now. `None` for a figure
    /// (`route::is_routed`) and for an element written with no path.
    fn path_stamp(&self) -> Option<crate::ext::fingerprint::Fp> {
        if !route::is_routed(&self.n.shape.sheet) {
            return None;
        }
        let path = match &self.file_route {
            Some(held) => held.iter().find(|(name, _)| name == "svg:d").map(|(_, value)| value.as_str()),
            None => (!self.no_path && !self.ed.legacy).then_some(self.path.as_str()),
        };
        path.and_then(crate::ext::tier3::route_fp)
    }

    fn styles(&mut self) -> Result<(), WriteError> {
        let ops = std::mem::take(&mut self.ops);
        (self.graphic, self.paragraph) = self.ed.line_styles((self.asread.as_ref(), &self.n.shape), ops, &self.dia, &self.parents)?;
        Ok(())
    }

    fn tag(&mut self) {
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{0}:connector{1}", self.pfx.draw, self.pfx.declare);
        // **A connector another connector is glued to is named**: the end that names it was written with the id given it, and a connector written without one would leave that end
        // naming nothing, so that the file read back has it free (its glue lost, its ends values) where the drawing had it glued.
        let styles = (self.graphic.as_deref(), self.paragraph.as_deref(), self.layer_text.as_deref());
        tag.push_str(&self.ed.head_attrs(HeadAttrs { n: self.n, pfx: self.pfx, styles, z: self.z, id: self.id, wrote: &mut wrote }));
        if let Some(t) = &self.draw_type {
            tag.push_str(&self.pfx.attr(Ns::Draw, "type", t));
        }
        self.tag = tag;
        self.wrote = wrote;
    }

    fn glue_attrs(&mut self) -> Result<(), WriteError> {
        let (id_of, glue_of, free) = self.targets;
        for (start, label) in [(true, "start"), (false, "end")] {
            let Some(c) = self.connects.iter().find(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == start)) else { continue };
            // An end glued to a connector is written free, where it is drawn: its glue is carried in DiaCraft's data.
            if c.to_part.is_some_and(|part| free(c.to_sheet, part)) {
                continue;
            }
            let target = id_of(c.to_sheet).ok_or(WriteError::Unsupported("a connector glued to a shape the writer cannot name"))?;
            self.tag.push_str(&self.pfx.attr(Ns::Draw, &format!("{label}-shape"), &target));
            match c.to_part {
                Some(3) => {}
                Some(p) if p >= 100 => {
                    let attr = format!("{label}-glue-point");
                    let id = glue_of(c.to_sheet, p - 100)
                        .ok_or(WriteError::Unsupported("a connector glued to a connection point past the ones a shape can hold"))?;
                    self.tag.push_str(&self.pfx.attr(Ns::Draw, &attr, &id.to_string()));
                    let [at_start, at_end] = &mut self.named;
                    *if start { at_start } else { at_end } = Some(id);
                    self.wrote.push((Ns::Draw, if start { "start-glue-point" } else { "end-glue-point" }));
                }
                _ => return refuse("a connection of a kind the writer does not know"),
            }
        }
        Ok(())
    }

    fn ends_and_path(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        if self.asread.is_some() {
            let ends = self.ed.ends_attrs(self.asread.as_ref(), sheet, self.ends, self.pfx, &mut self.wrote)?;
            self.tag.push_str(&ends);
        } else {
            let values = [
                ("x1", self.ends[0].0),
                ("y1", self.diff.height - self.ends[0].1),
                ("x2", self.ends[1].0),
                ("y2", self.diff.height - self.ends[1].1),
            ];
            for (local, v) in values {
                self.tag.push_str(&self.pfx.attr(Ns::Svg, local, &self.ed.length(v)?));
                self.wrote.push((Ns::Svg, static_name(local)));
            }
        }
        // The route as a path is ODF 1.2's: a connector of a part of ODF 1.0 or 1.1 is its ends (the schemas of those versions have neither `svg:d` nor `svg:viewBox` on a
        // `draw:connector`).
        if let Some(held) = &self.file_route {
            let held = self.ed.held_route(self.pfx, held)?;
            self.tag.push_str(&held);
        } else if self.no_path {
        } else if !self.ed.legacy {
            self.tag.push_str(&self.pfx.attr(Ns::Svg, "d", &self.path));
            self.tag.push_str(&self.pfx.attr(Ns::Svg, "viewBox", &self.view_box));
            self.wrote.push((Ns::Svg, "d"));
            self.wrote.push((Ns::Svg, "viewBox"));
            self.skew();
        }
        Ok(())
    }

    /// How far the legs stand from where another program puts them, for a right-angled connector: the other types have no such legs.
    fn skew(&mut self) {
        let is_right_angled = self.draw_type.as_deref().is_none_or(|kind| kind == "standard");
        let skew = self.ed.line_skew(&self.segs, (self.diff.page_at, self.n.shape.id), (self.diff.height, self.named)).filter(|_| is_right_angled);
        if let Some(skew) = skew {
            self.tag.push_str(&self.pfx.attr(Ns::Draw, "line-skew", &skew));
            self.wrote.push((Ns::Draw, "line-skew"));
        }
    }

    fn finish(&mut self) -> Result<Element, WriteError> {
        self.ed.work.charge_attribute(self.ed.limits)?;
        let tier2 = (!self.dia.is_empty()).then(|| Arc::new(std::mem::take(&mut self.tier2)));
        self.ed.text_style_element(&self.n.shape.sheet, &self.parents)?;
        self.ed.kept_tag(&mut self.tag, self.pfx)?;
        Ok((
            format!(
                "{tag}>{before}{paragraphs}{body}</{}:connector>",
                self.pfx.draw,
                tag = self.tag,
                before = self.kept_before,
                paragraphs = self.paragraphs,
                body = self.kept_body
            ),
            NewWrote { attrs: std::mem::take(&mut self.wrote), paras: std::mem::take(&mut self.read), tier2, ..NewWrote::default() },
        ))
    }
}

impl Connector<'_, '_, '_, '_> {
    /// **Whether a read of what is written gives back the rows of the route**. The reader lays the rows of the path along the ends, as
    /// values on the file's grid of 0.01 mm, with no formula. So they come back when the path is the file's own, which they were read from; when no path is written and they are the
    /// straight stand-in the reader makes then, or the route that the open of the file made in its place and makes again; and when they are straight rows of plain numbers in the frame the reader
    /// makes ([`route::rows_read_back`]) and each point of the path is on the grid. Any other route (a formula, a curve, a frame of its own, a point off the grid) rides whole in DiaCraft's data, its `NoFill` with it.
    fn route_comes_back(&self, sheet: &Sheet) -> bool {
        if self.file_route.is_some() {
            return true;
        }
        if self.no_path {
            return is_plain_line(sheet) || self.asread.as_ref().is_some_and(|read| read.routed_open.is_some());
        }
        let height = self.diff.height;
        let on_grid = |n: f64| (n - n.round()).abs() <= GRID_SLACK;
        let point = |(x, y): (f64, f64)| on_grid(x * route::HUNDREDTHS_PER_INCH) && on_grid((height - y) * route::HUNDREDTHS_PER_INCH);
        let path_on_grid = !self.segs.is_empty()
            && self.segs.iter().all(|seg| match *seg {
                route::Seg::Move(p) | route::Seg::Line(p) => point(p),
                route::Seg::Curve(..) => false,
            });
        path_on_grid && route::rows_read_back(sheet) && straight_rows_of_numbers(sheet)
    }
}

/// Whether an `ObjType` holds the flag 2 and not 4.
fn says_routable(obj_type: f64) -> bool {
    let rounded = obj_type.round();
    if !(0.0..=255.0).contains(&rounded) {
        return false;
    }
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked to be from 0 to 255")]
    let flags = rounded as u8;
    flags & 2 != 0 && flags & 4 == 0
}

/// Whether every `Geometry` section of `sheet` holds only `MoveTo` and `LineTo` rows of plain numbers: no formula, and nothing else of a cell's own.
fn straight_rows_of_numbers(sheet: &Sheet) -> bool {
    let plain = |cell: &diacraft_doc::Cell| {
        matches!(cell.formula, diacraft_doc::FormulaSlot::Absent)
            && cell.extra.is_none()
            && cell.raw.is_empty()
            && cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some()
    };
    let straight = |row: &Arc<diacraft_doc::Row>| matches!(row.row_type.as_deref(), Some("MoveTo" | "LineTo")) && row.cells.values().all(plain);
    sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").all(|s| s.rows.iter().all(straight))
}

/// A new connector written as its `draw:connector` element: its type, its ends, its glue, its path, its text and its style.
pub(super) fn connector_text(ed: &mut Editor<'_, '_>, args: ConnectorText<'_, '_>) -> Result<Element, WriteError> {
    let mut connector = Connector::start(ed, args)?;
    connector.route_type();
    connector.own_route()?;
    connector.route_cells()?;
    connector.route_path()?;
    connector.text()?;
    connector.style()?;
    connector.glued_ends();
    connector.layer()?;
    connector.native()?;
    connector.styles()?;
    connector.tag();
    connector.glue_attrs()?;
    connector.ends_and_path()?;
    connector.finish()
}

/// Whether the connector of this sheet holds the marker of a route DiaCraft makes, `User.DiaCraftRoute`.
pub(super) fn is_marked(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "User").flat_map(|s| s.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).any(|name| name == "DiaCraftRoute")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connector_text/tests.rs"]
mod tests;
