//! What a new shape keeps of the markup of the file it was read from.

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_doc::RawElement;

use crate::ext::words_image;
use crate::read::kept::odfdoc::OTHER;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::Need;
use crate::write::markup::scan::ScanPage;
use crate::write::model::shapes_as_read::AsRead;
use crate::write::splice::shapes::glue::ModelPoints;
use crate::write::{markup::kept, markup::scan, model, splice};

use super::connection_points::model_points::Listing;
use super::{
    AltRows, Editor, KeptMarkup, KeptText, Kind, LineGlue, NewShape, WriteError, goes_before_text, local_of, place_in_custom, refuse, rows_are_own,
    usual_name, with_paired_ids, written_attributes,
};

/// What the kept markup of one new shape carries from phase to phase.
struct KeptFile<'a, 'e, 'w> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    kept: &'a diacraft_doc::Kept,
    kind: Kind,
    frame: bool,
    page: &'a ScanPage,
    pfx: &'a Pfx,
    read: Option<&'a AsRead>,
    as_read: bool,
    out: KeptMarkup,
    held_first: Option<usize>,
    has_geometry: bool,
    after_content: bool,
    written_from_rows: bool,
    lists_rows: Option<bool>,
    nodes: Vec<(&'a diacraft_doc::RawNode, u32)>,
    points: Option<ModelPoints>,
}

impl<'a, 'e, 'w> KeptFile<'a, 'e, 'w> {
    fn count(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        self.ed.work.charge_steps(kept.raw.len().saturating_add(kept.kept.len()).saturating_add(1))?;
        Ok(())
    }

    /// The attributes the shape kept, with the `xml:id` a `draw:id` that stands alone needs beside it (see [`with_paired_ids`]); a `draw:id` that is no name is said in the note.
    fn attributes(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        let written = written_attributes(self.kind);
        let mut size = 0usize;
        // The declarations the reader kept beside the attributes whose prefix an element above the shape declared: each binds its prefix, for the attributes of this shape, to the
        // namespace the attribute was read in. A declaration XML Namespaces does not allow binds nothing.
        let mut locals: HashMap<&str, &str> = kept
            .raw
            .iter()
            .filter_map(|(name, value)| kept::declared_by(name).filter(|prefix| kept::declaration_ok(prefix, value)).map(|prefix| (prefix, value)))
            .collect();
        // The reader keeps a name of the 3-D scene under `dr3d:` with no declaration (`Names::usual_name`): where nothing binds `dr3d`, it is ODF's namespace of the scene.
        if !locals.contains_key("dr3d") && matches!(self.ed.need(self.page, "dr3d", self.pfx, (true, None)), Need::Unknown) {
            locals.insert("dr3d", scan::DR3D_URI);
        }
        // The model path never copies a shape, so the ids that a shape of the file held are written as the file had them, whether a connector names it or not. In a file
        // that is saved into, the shape is a new one: it has the id that a connector names it by ([`Editor::new_target_id`]) or none, for another may have taken its own.
        let own_ids = self.ed.work.model_path && self.n.object.is_none();
        let (held, no_id) = with_paired_ids(&kept.raw, self.ed.legacy)?;
        self.out.left_attrs = self.out.left_attrs.saturating_add(if own_ids { no_id } else { 0 });
        for (name, value) in held {
            // A shape read from a file keeps its own `draw:text-style-name`; a new shape names the paragraph style the writer makes it.
            let own_text_style = self.as_read && name == "draw:text-style-name";
            let own_id = own_ids && matches!(name, "xml:id" | "draw:id");
            if (written.contains(&name) && !own_text_style && !own_id) || name == "draw:z-index" || name.starts_with("xmlns") {
                continue;
            }
            let name = self.bound_name(name, &locals);
            let name = &*name;
            if !kept::is_qname(name) || splice::has_bad_char(value) {
                return refuse(splice::WORDS_XML_CHAR);
            }
            // (The style of the text is found when the element is written, with the rows of its words: `Editor::text_style_element`.)
            let led = if name.ends_with(":style-name") { self.ed.name_that_leads(OTHER, value)? } else { None };
            let value = led.as_deref().unwrap_or(value);
            if self.ed.carry_attribute(self.kind, (name, value), &locals, (self.page, self.pfx), (&mut self.out, &mut size))? {
                continue;
            }
            let escaped = usize::try_from(splice::escaped_len(value, b'"')).unwrap_or(usize::MAX);
            size = size.saturating_add(name.len()).saturating_add(escaped).saturating_add(4);
            if size > super::MOST_KEPT_PER_SHAPE {
                return refuse(super::WORDS_KEPT_BIG);
            }
            let uri = match name.split_once(':') {
                // A name with no prefix is in no namespace, wherever it is written.
                None => None,
                Some((prefix, _)) => match self.ed.need(self.page, prefix, self.pfx, (true, locals.get(prefix).copied())) {
                    Need::Bound(uri) => Some(uri),
                    Need::Declare(uri) => {
                        if !self.out.declare.iter().any(|(p, _)| p == prefix) {
                            self.out.declare.push((prefix.to_owned(), uri.clone()));
                        }
                        Some(uri)
                    }
                    Need::Unknown => {
                        self.out.left_attrs = self.out.left_attrs.saturating_add(1);
                        continue;
                    }
                },
            };
            self.out.attrs.push((name.to_owned(), value.to_owned(), uri));
        }
        Ok(())
    }

    /// The name the kept attribute `name` is written under. The reader keeps a name of the drawing, SVG or text namespace under the usual prefix, with no declaration
    /// (`Names::usual_name`): where the place binds that namespace to another prefix only, the attribute is written under that one.
    fn bound_name<'n>(&self, name: &'n str, locals: &HashMap<&str, &str>) -> Cow<'n, str> {
        let Some((prefix, local)) = name.split_once(':') else { return Cow::Borrowed(name) };
        let written = match prefix {
            "draw" => &self.pfx.draw,
            "svg" => &self.pfx.svg,
            "text" => &self.pfx.text,
            _ => return Cow::Borrowed(name),
        };
        let unbound = || !locals.contains_key(prefix) && matches!(self.ed.need(self.page, prefix, self.pfx, (true, None)), Need::Unknown);
        if written != prefix && unbound() { Cow::Owned(format!("{written}:{local}")) } else { Cow::Borrowed(name) }
    }

    /// What ODF puts before a group's members: its title and description, its event listeners and its own glue points (`goes_before_text`), written in the `draw:g` as they were read
    /// (a connector glued to a point names it, and the reader makes its row of it again). **The title and the description that became the group's alt text are not written from here**:
    /// `put_alt_text` writes them from the rows, so the first plain one of each kind (the one the reader read into its row, [`AltRows`]) is passed over. What else a group keeps has no place in it,
    /// and is said.
    fn group_children(&mut self) -> Result<bool, WriteError> {
        if self.kind != Kind::Group {
            return Ok(false);
        }
        let kept = self.kept;
        let said = diacraft_doc::alt_text::read(&self.ed.resolver, &diacraft_doc::SheetRef::Shape(self.n.at.clone()));
        let [title_said, description_said] = [!said.title.text.is_empty(), !said.description.text.is_empty()];
        let mut before: Vec<&'a diacraft_doc::RawNode> = Vec::new();
        let mut rows = AltRows::default();
        for placed in kept.kept.iter() {
            match &placed.node {
                diacraft_doc::RawNode::Element(e) => {
                    let uri = self.name_uri(e);
                    let local = local_of(&e.name);
                    if !goes_before_text(uri.as_deref(), local) {
                        self.out.left_elements = self.out.left_elements.saturating_add(1);
                        continue;
                    }
                    if rows.takes(e, uri.as_deref()) {
                        continue;
                    }
                    // A `draw:g` holds one title and one description: the one the rows say stands, and the other is left out.
                    let said_by_rows = match (uri.as_deref(), local) {
                        (Some(scan::SVG_URI), "title") => title_said,
                        (Some(scan::SVG_URI), "desc") => description_said,
                        _ => false,
                    };
                    if said_by_rows {
                        self.out.left_elements = self.out.left_elements.saturating_add(1);
                        continue;
                    }
                    before.push(&placed.node);
                }
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
                _ => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        if !model::bounded(before.iter().copied(), super::MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(super::WORDS_KEPT_BIG));
        }
        for node in before {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
            let linked = self.ed.link_out_of_the_package(el, self.page, self.pfx)?;
            let el = linked.as_ref().unwrap_or(el);
            match self.ed.kept_element(el, self.page, self.pfx)? {
                Some((text, uri)) => self.out.push_before(uri.as_deref(), local_of(&el.name), &text),
                None => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        Ok(true)
    }

    fn name_uri(&self, el: &RawElement) -> Option<String> {
        self.ed.name_uri(el, self.page, self.pfx)
    }

    /// A custom shape's geometry element is the one in ODF's drawing namespace, by the namespace its prefix stands for where it is written. The outline of a shape the file's element
    /// still says is made again from the rows when the element cannot be written (a prefix nothing binds, markup XML cannot hold, or more than a shape may keep): the file's own markup
    /// of it is not written, and the save says so.
    fn geometry(&mut self) -> Result<(), WriteError> {
        let kind = self.kind;
        let (page, pfx) = (self.page, self.pfx);
        let is_geometry = |ed: &Editor<'_, '_>, e: &RawElement| {
            kind == Kind::Custom && local_of(&e.name) == "enhanced-geometry" && ed.name_uri(e, page, pfx).as_deref() == Some(scan::DRAW_URI)
        };
        let held_geometry =
            if kind == Kind::Custom { crate::write::styling::held::enhanced_geometry(&self.n.shape, |e| is_geometry(self.ed, e)) } else { None };
        self.has_geometry = held_geometry.is_some();
        self.out.read_mirrors = match held_geometry {
            Some(el) => splice::shapes::mirrors::mirrors_of(el),
            None if kind == Kind::Picture => self.ed.held_style_mirrors(self.read)?,
            None => (false, false),
        };
        if let Some(el) = held_geometry
            && model::bounded_element(el, super::MOST_KEPT_PER_SHAPE)
        {
            self.held_first = self.ed.held_geometry_markup(el, (self.n, self.read.and_then(|r| r.style.as_deref())), page, pfx, &mut self.out)?;
        }
        if held_geometry.is_some() && self.out.geometry.is_none() {
            self.out.left_elements = self.out.left_elements.saturating_add(1);
        }
        Ok(())
    }

    /// Sorts what the shape kept into the elements to write and what has no place in the element.
    fn outline_and_nodes(&mut self) -> Result<(), WriteError> {
        let kept = self.kept;
        let kind = self.kind;
        // A frame puts its title, listeners and glue points after its content; a custom shape written for a frame puts them where a custom shape does.
        self.after_content = self.frame && kind != Kind::Custom;
        self.written_from_rows = kind == Kind::Custom && self.out.geometry.is_none();
        for placed in kept.kept.iter() {
            match &placed.node {
                diacraft_doc::RawNode::Element(e)
                    if kind == Kind::Custom && local_of(&e.name) == "enhanced-geometry" && self.name_uri(e).as_deref() == Some(scan::DRAW_URI) => {}
                diacraft_doc::RawNode::Element(_) => self.nodes.push((&placed.node, placed.after)),
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
                // A text, a comment or an instruction a shape kept beside its elements has no place in the element written: said.
                _ => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        if !model::bounded(self.nodes.iter().map(|(node, _)| *node), super::MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(super::WORDS_KEPT_BIG));
        }
        Ok(())
    }

    /// **The glue points of the rows the session changed, or of a shape that stands otherwise than its file had it**: the elements the file had stand for rows that are as they were read, and the
    /// rows it added have none.
    fn model_points(&mut self) -> Result<(), WriteError> {
        let listing = Listing { held_first: self.held_first, from_rows: self.written_from_rows, mirrors: self.out.read_mirrors };
        self.points = self.ed.model_points(self.n, self.kind, self.read, listing, self.pfx)?;
        Ok(())
    }

    /// The children kept whole, in place, and the glue points the rows added written with them. A shape whose text is the model's (a text typed on a callout or a dimension line,
    /// whose words were the element's till then) has that one written, and keeps no `text:p` and no `text:list` of the element it was read from.
    ///
    /// **A custom shape written from its rows that lists them as its own glue points keeps no `draw:glue-point` element of its file**: a rectangle or an ellipse that was
    /// flipped is written as a custom shape, whose geometry lists every row; an element beside the list is a point more, with an id the list already holds. A line, an outline of a line or a picture that
    /// writes its rows as glue points of its own keeps none either (`LineGlue`, `picture_glue::of`). The children are the elements, but the geometry element (written in another form: the one held, or one made
    /// from the rows), each with the namespaces it needs.
    fn children(&mut self) -> Result<(), WriteError> {
        let nodes = std::mem::take(&mut self.nodes);
        let (kind, frame) = (self.kind, self.frame);
        let models_text = self.n.shape.text.as_ref().is_some_and(|text| !text.parts.is_empty());
        let mut steps = 0;
        for (node, stood_after) in nodes {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
            let changed = words_image::takes_words(el, self.n.shape.text.as_deref());
            let first = words_image::words_first(el).filter(|_| changed);
            let el = &*words_image::for_file(el, changed);
            if models_text && matches!(&*usual_name(&el.name, self.name_uri(el).as_deref()), "text:p" | "text:list") {
                continue;
            }
            let own = frame && self.ed.is_the_frames_picture(self.n, el, self.page, self.pfx)?;
            let linked = self.ed.link_out_of_the_package(el, self.page, self.pfx)?;
            let el = linked.as_ref().unwrap_or(el);
            let Some(anew) = self.ed.table_anew(self.n, el, self.page)? else { continue };
            let el = &*anew.element;
            // (Whether a glue point is written is asked by the id that its file gave it.)
            let is_a_point = |uri: Option<&str>| usual_name(&el.name, uri) == "draw:glue-point";
            let points = self.points.as_ref().filter(|_| is_a_point(self.name_uri(el).as_deref()));
            let renumbered = points.and_then(|points| points.renumbered(el));
            match self.ed.kept_element_declaring(renumbered.as_ref().unwrap_or(el), self.page, self.pfx)? {
                Some((text, uri, declared)) => {
                    let text = anew.filled(text);
                    if own && uri.as_deref() == Some(scan::DRAW_URI) {
                        self.out.image = true;
                    }
                    // An element of a row that was taken away or edited is taken out; the row is given its own, below.
                    let is_point = uri.as_deref() == Some(scan::DRAW_URI) && local_of(&el.name) == "glue-point";
                    // Whether the shape lists its rows is worked out when the first such element is met, and once: a shape with none pays nothing.
                    let stale = is_point
                        && (*self.lists_rows.get_or_insert_with(|| {
                            (self.written_from_rows && rows_are_own(&self.n.shape.sheet, None))
                                || LineGlue::of(self.n, kind, &mut steps).is_some_and(|glue| glue.is_own())
                                || (kind == Kind::Picture && super::connection_points::picture_glue::of(self.n, self.ed.work.model_path).is_some())
                        }) || self.points.as_ref().is_some_and(|p| !p.keeps(&el.attrs)));
                    if stale {
                        continue;
                    }
                    if goes_before_text(uri.as_deref(), local_of(&el.name)) {
                        if self.after_content {
                            // A frame's glue points stand before its title and its description.
                            if uri.as_deref() == Some(scan::SVG_URI) {
                                self.put_points_after();
                            }
                            self.out.after.push_str(&text);
                        } else {
                            self.out.push_before(uri.as_deref(), local_of(&el.name), &text);
                        }
                        continue;
                    }
                    let kept = (el, uri.as_deref(), text.as_str());
                    if super::beside_text::put_empty_text(self.ed, self.n, (kind, frame), kept, (self.page, self.pfx), &mut self.out)? {
                        continue;
                    }
                    if place_in_custom(kind, &mut self.out, (el, stood_after), (&text, uri.as_deref(), &declared)) {
                        continue;
                    }
                    if frame && kind == Kind::Picture {
                        self.ed.note_replacement(&mut self.out, stood_after > 0, self.n, el, self.page, self.pfx)?;
                    }
                    // A picture frame writes its own picture between the children that stood before the one it showed and those that stood after it.
                    if frame && kind == Kind::Picture && local_of(&el.name) == "image" {
                        self.out.push_image(stood_after > 0, &text, changed, first);
                        continue;
                    }
                    if frame && kind == Kind::Picture && stood_after > 0 {
                        self.out.behind.push_str(&text);
                        continue;
                    }
                    self.out.body.push_str(&text);
                }
                None => self.out.left_elements = self.out.left_elements.saturating_add(1),
            }
        }
        self.ed.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        if self.after_content {
            self.put_points_after();
        } else if let Some(points) = &self.points {
            self.out.before.push_str(&points.made);
        }
        Ok(())
    }

    /// Puts the glue points the shape writes anew after the content of its frame, once.
    fn put_points_after(&mut self) {
        if let Some(points) = &mut self.points {
            self.out.after.push_str(&std::mem::take(&mut points.made));
        }
    }
}

impl Editor<'_, '_> {
    /// [`Editor::kept_element`], with the declarations put on the element. The styles that it names are found or written ([`Editor::with_names_that_lead`]).
    pub(super) fn kept_element_declaring(&mut self, el: &RawElement, page: &ScanPage, pfx: &Pfx) -> Result<Option<KeptText>, WriteError> {
        let led = self.with_names_that_lead(el, OTHER)?;
        self.element_declaring(led.as_ref().unwrap_or(el), page, pfx)
    }
}

impl KeptMarkup {
    /// Adds a child kept from the file to what stands before a shape's text, and notes where its title ends.
    fn push_before(&mut self, uri: Option<&str>, local: &str, text: &str) {
        self.before.push_str(text);
        if uri == Some(scan::SVG_URI) && local == "title" && self.title_end == 0 {
            self.title_end = self.before.len();
        }
    }
}

/// [`Editor::kept_markup`] without the alt text: what the shape keeps of the markup of the file it was read from.
pub(super) fn kept_markup_of_file(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    page: &ScanPage,
    pfx: &Pfx,
    read: Option<&AsRead>,
) -> Result<KeptMarkup, WriteError> {
    let as_read = read.is_some();
    let mut out = KeptMarkup::default();
    out.beside.no_words = n.shape.text.as_ref().is_none_or(|text| text.parts.is_empty());
    // A save into the file writes little of what a new shape kept of its file: the other pictures of a frame, the connection points of a group and of a line, and an object, which is
    // written as its own element again, one that an undo brought back among them.
    if !ed.work.model_path && n.object.is_none() && !AsRead::is_written_with(kind, as_read) {
        if kind == Kind::Picture {
            super::picture_text::other_images::put(ed, n, (page, pfx), &mut out)?;
        }
        super::connection_points::file_points::put(ed, (n, kind), (page, pfx), &mut out)?;
        ed.keep_named_side(n, pfx, &mut out)?;
        return Ok(out);
    }
    if matches!(kind, Kind::Picture | Kind::Object) {
        ed.kept_in_image(n, page, pfx, &mut out)?;
    }
    super::beside_text::put(ed, n, (kind, frame), (page, pfx), &mut out)?;
    let Some(data) = n.shape.ext.get() else { return Ok(out) };
    let kept = &data.odf.kept;
    if kept.raw.is_empty() && kept.kept.is_empty() {
        return Ok(out);
    }
    let mut state = KeptFile {
        ed,
        n,
        kept,
        kind,
        frame,
        page,
        pfx,
        read,
        as_read,
        out,
        held_first: None,
        has_geometry: false,
        after_content: false,
        written_from_rows: false,
        lists_rows: None,
        nodes: Vec::new(),
        points: None,
    };
    // Counted before anything is made: each attribute and child is a step (and the `xml:id` that may go beside a `draw:id`).
    state.count()?;
    state.attributes()?;
    if state.group_children()? {
        return Ok(state.out);
    }
    state.geometry()?;
    state.outline_and_nodes()?;
    state.model_points()?;
    state.children()?;
    Ok(state.out)
}
