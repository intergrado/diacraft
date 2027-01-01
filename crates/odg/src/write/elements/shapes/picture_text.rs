//! A new picture written as a `draw:frame` holding a `draw:image`.

pub(in crate::write) mod kept_words;
pub(in crate::write) mod linked;
pub(in crate::write) mod other_images;
mod replacement;

use std::sync::Arc;

use diacraft_doc::Media;
use diacraft_doc::standin::Original;

use crate::ext::native::Display;
use crate::ext::payload;
use crate::read::values::names::Ns;
use crate::read::{Affine, values};
use crate::write::changes::compare::{NewShape, PageDiff};
use crate::write::elements::own::{self, Pose};
use crate::write::elements::picture::{PictureType, WORDS_NO_STANDIN, XLINK_URI, picture_type, written_type};
use crate::write::elements::picture_box;
use crate::write::elements::picture_words;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::AsRead;
use crate::write::splice::escape_value;
use crate::write::styling::fx::Stands;
use crate::write::styling::stylemap::{Op, Val};

use super::Parents;
use super::native_style::native_style_standing;
use super::{Editor, Element, Kind, NewWrote, TierCtx, WriteError, rebuilt_connection, refuse, static_name, turn_and_flips};

/// What writing one picture carries from phase to phase.
struct Picture<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    /// The picture and its type. An object may have none to stand for it.
    media: Option<(&'a Arc<Media>, PictureType<'a>)>,
    /// Where the picture is linked to, or what an object names as its picture, when the drawing does not hold it ([`linked::address`], [`linked::not_held`]).
    link: Option<&'a str>,
    original: Option<Original>,
    parents: Parents,
    pose: Pose,
    here: Pose,
    angle: f64,
    flip: (bool, bool),
    frame_turn: f64,
    kept_body: String,
    kept_after: String,
    alt: (String, String),
    kept_behind: String,
    kept_replacement: bool,
    /// The images the frame keeps that take its words too, and how many stand before the picture shown.
    kept_words: kept_words::KeptWords,
    /// Whether the frame is that of an embedded object or a table. **Such a frame says no flip**: no program draws an object mirrored, so its flips ride in DiaCraft's data (
    /// bullet on flips, item 6).
    object: bool,
    /// What the picture's `draw:image` holds: the paragraphs of the shape's text, or those of another program that the shape keeps.
    in_image: String,
    holds_text: bool,
    /// What each paragraph of the text reads as, and its plain characters.
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    asread: Option<AsRead>,
    ops: Vec<Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    w: f64,
    h: f64,
    layer_text: Option<String>,
    layer_row: Option<u32>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    /// The cells of the picture's box that `fo:clip` gives back, which DiaCraft's data does not carry.
    given: Vec<&'static str>,
    own_image: bool,
    png: Option<Arc<Media>>,
    entry: Option<String>,
    png_entry: Option<String>,
    graphic: Option<String>,
    paragraph: Option<String>,
    tag: String,
    wrote: Vec<(crate::read::values::names::Ns, &'static str)>,
    close: String,
    image: String,
    replacement: String,
}

impl<'a, 'e, 'w, 't> Picture<'a, 'e, 'w, 't> {
    fn start(
        ed: &'a mut Editor<'e, 'w>,
        n: &'a NewShape,
        diff: &'a PageDiff,
        pfx: &'a Pfx,
        (id, z): (Option<&'a str>, Option<i64>),
        tc: &'a TierCtx<'t>,
    ) -> Result<Picture<'a, 'e, 'w, 't>, WriteError> {
        let sheet = &*n.shape.sheet;
        let picture = n.shape.foreign.as_ref().and_then(|f| f.picture.as_ref());
        let object = picture_words::is_object(&n.shape);
        // The picture that a file names for an object and does not have is named again: the frame is as it was.
        let link = if object { linked::not_held(&n.shape) } else { linked::address(&n.shape) };
        if picture.is_none() && link.is_none() && !object {
            return refuse("a new picture with no picture");
        }
        crate::write::splice::names_are_writable(&n.shape)?;
        // A picture on a style sheet names it as the parent of its own style, as a custom shape does (279 visits were refused
        // for it); links that no graphic and paragraph style can say are refused in words.
        let parents = ed.parents_of(sheet)?;
        if !n.shape.children.is_empty() {
            return refuse(crate::write::save::refusal_place::PICTURE_GROUP);
        }
        // The kind of picture by its own bytes, as the reader judges: the formats it holds (an SVG also by its given type), and any other as its file called it.
        // (The picture beside a table whose words changed shows the words it had.)
        let media = picture.filter(|_| ed.table_changed(n).is_none()).map(|media| (media, written_type(media)));
        // An SVG or a WebP picture is two images, the original and the PNG that stands for it. (An object has the images its frame had.)
        let original = picture.filter(|_| n.object.is_none()).and_then(|media| Original::of_media(media));
        Ok(Picture {
            ed,
            n,
            diff,
            pfx,
            id,
            z,
            tc,
            media,
            link,
            original,
            parents,
            pose: Pose { centre: (0.0, 0.0), lin: [1.0, 0.0, 0.0, 1.0], size: (0.0, 0.0) },
            here: Pose { centre: (0.0, 0.0), lin: [1.0, 0.0, 0.0, 1.0], size: (0.0, 0.0) },
            angle: 0.0,
            flip: (false, false),
            frame_turn: 0.0,
            kept_body: String::new(),
            kept_after: String::new(),
            alt: (String::new(), String::new()),
            kept_behind: String::new(),
            kept_replacement: false,
            kept_words: kept_words::KeptWords::default(),
            object,
            in_image: String::new(),
            holds_text: false,
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            asread: None,
            ops: Vec::new(),
            style_names: Vec::new(),
            display: None,
            w: 0.0,
            h: 0.0,
            layer_text: None,
            layer_row: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            given: Vec::new(),
            own_image: false,
            png: None,
            entry: None,
            png_entry: None,
            graphic: None,
            paragraph: None,
            tag: String::new(),
            wrote: Vec::new(),
            close: String::new(),
            image: String::new(),
            replacement: String::new(),
        })
    }

    /// Where the picture is on the page, through the groups round it (a member of a new group has its cells in the group's frame: `n.outer` takes them to the page, as it
    /// does for a custom shape), and where it is in its own parent's frame, which is where the reader rebuilds it.
    fn place(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        self.pose = own::pose_2d(sheet, &self.n.outer).ok_or(WriteError::Unsupported("a new picture whose frame is not numbers"))?;
        self.here = own::pose_2d(sheet, &Affine::IDENTITY).ok_or(WriteError::Unsupported("a new picture whose frame is not numbers"))?;
        // A turn is written as a custom shape's is (`draw:transform`), and the reader gives it back as `Angle`. A flip is `style:mirror` on the picture's own style, a vertical one with a half
        // turn more (`picture::mirrored_and_half_turned`).
        (self.angle, self.flip) = turn_and_flips(sheet, &self.pose, self.n.outer_turn)?;
        self.frame_turn = if self.object { self.angle } else { crate::write::elements::picture::written_turn(self.angle, self.flip) };
        Ok(())
    }

    fn take_kept(&mut self) {
        self.kept_body = std::mem::take(&mut self.ed.kept.body);
        self.kept_after = std::mem::take(&mut self.ed.kept.after);
        self.alt = std::mem::take(&mut self.ed.kept.alt);
        self.kept_behind = std::mem::take(&mut self.ed.kept.behind);
        self.kept_replacement = self.ed.kept.replacement == Some(true);
        self.kept_words = std::mem::take(&mut self.ed.kept.picture_words);
        // The paragraphs the picture's `draw:image` held, for the `draw:image` written.
        self.in_image = std::mem::take(&mut self.ed.kept.in_image);
        self.asread = self.ed.kept.read.take();
    }

    /// The text of the picture, as the paragraphs of its `draw:image`. **An object frame has no place for one**: its text rides in DiaCraft's data, and the save says so when it has words.
    fn words(&mut self) -> Result<(), WriteError> {
        if !picture_words::in_image(&self.n.shape) {
            if picture_words::holds_words(&self.n.shape) {
                self.ed.notes.push(crate::SaveNote::ObjectWords { page: self.diff.page_at, shape: self.n.shape.id });
            }
            return Ok(());
        }
        if !self.in_image.is_empty() && picture_words::holds_others_words(&self.n.shape) {
            return refuse(picture_words::WORDS_TAKEN);
        }
        let (paragraphs, holds_text, read, plain, text_native) = self.ed.paragraphs_sized(self.n, self.pfx, self.asread.is_some())?;
        // A text with no character the file shows (a hidden one) has no paragraph.
        if holds_text {
            if self.kept_words.shown_takes_them() {
                self.in_image.push_str(&paragraphs);
            }
            // (Each image that takes the words is counted before they are put into it.)
            self.ed.count_markup(paragraphs.len().saturating_mul(self.kept_words.count()))?;
            self.kept_words.put(&mut self.kept_body, &mut self.kept_behind, &paragraphs);
            self.read = read;
        }
        self.holds_text = holds_text;
        self.plain = plain;
        self.text_native = text_native;
        Ok(())
    }

    fn style(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let look = crate::write::styling::shadow::shown(&self.ed.resolver, &self.n.at, sheet);
        // The border and the ground of the frame are the outline's, which a picture need not show.
        let look = crate::write::styling::unseen::shown(sheet, look, self.asread.is_some());
        let stands =
            Stands::of(self.n.outer_turn.then(sheet), sheet, |_| None).with_outline(self.ed.work.shown.outline(self.n.at.owner, self.n.shape.id));
        let (_, mut ops, mut style_names) = native_style_standing(&look, self.asread.is_some(), stands);
        crate::write::styling::held::graphic_ops_said(&self.n.shape, false, &mut ops, &mut style_names);
        crate::ext::native::gradient::say_solid(&mut ops, &self.ed.resolver, &diacraft_doc::SheetRef::Shape(self.n.at.clone()), sheet);
        let mut ops = if self.asread.is_some() || self.ed.work.model_path { self.ed.in_cell_units(ops, sheet) } else { ops };
        self.ed.turn_words(self.asread.as_ref().and_then(|read| read.style.as_deref()), sheet, (&mut ops, &mut style_names))?;
        let mut display = crate::write::styling::fx::display_of(sheet, &ops, self.asread.is_some());
        crate::write::styling::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        crate::write::styling::unseen::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        self.ed.say_cap(self.n, (self.asread.is_some(), false, &style_names), &mut ops, &mut display);
        self.ed.say_what_is_read(self.n, &ops, &mut style_names, &mut display)?;
        if !self.object {
            let held_mirror = self.ed.held_style_mirrors(self.asread.as_ref())? != (false, false);
            ops.extend(crate::write::elements::picture::mirror_op(self.flip, held_mirror));
            // How much of the picture can be seen: the style says it, and the data carries the cell only where the style cannot.
            // A picture that is all seen has no attribute: one is taken out only of a style that says it, so that a frame with no style is given none.
            let (said, is_alone) = crate::write::styling::stylemap::said_of(sheet);
            if let Ok(op) = crate::write::styling::stylemap::of_transparency(said.as_ref())
                && (op.val != Val::Remove || self.ed.holds_image_opacity(self.asread.as_ref())?)
            {
                ops.push(op);
                if is_alone {
                    style_names.push("Transparency");
                }
            }
            self.crop(&mut ops)?;
        }
        self.ops = ops;
        self.style_names = style_names;
        self.display = Some(display);
        Ok(())
    }

    /// The box of the picture as `fo:clip` says it: what the style written has of it, and the cells it gives back.
    fn crop(&mut self, ops: &mut Vec<Op>) -> Result<(), WriteError> {
        let held = match self.asread.as_ref().and_then(|read| read.style.as_deref()).filter(|name| !name.is_empty()) {
            Some(name) => self.ed.remainder_of(name)?,
            None => None,
        };
        let held = held.as_ref().and_then(|kept| kept.attrs.iter().find(|(ns, local, _)| *ns == values::names::Ns::Fo && local == "clip"));
        let Some((media, _)) = self.media else { return Ok(()) };
        let (unit, ed) = (self.ed.unit, &mut *self.ed);
        let said = picture_box::box_said(&self.n.shape.sheet, held.map(|(_, _, value)| value.as_str()), || ed.picture_size(media), unit);
        ops.extend(said.op);
        self.given = said.given;
        Ok(())
    }

    fn native(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let (w, h) = self.pose.size;
        let layer = self.diff.layers.of_new(self.n);
        let (layer_text, layer_row) = match &self.asread {
            Some(r) => self.ed.read_layer(r.layer_as_read(), sheet, &self.diff.layers)?,
            None => (Some(layer.name.clone()), layer.row),
        };
        let (read_turn, read_flips) = if self.object {
            crate::write::elements::picture::reading_unflipped(self.angle, self.n.outer_turn)
        } else {
            crate::write::elements::picture::reading(self.angle, self.flip, self.n.outer_turn)
        };
        let native = crate::ext::native::Native {
            alt: Some((self.alt.0.as_str(), self.alt.1.as_str())),
            frame: crate::ext::native::Frame::TwoD { cx: self.here.centre.0, cy: self.here.centre.1, w, h, angle: read_turn, flip: read_flips },
            style: &self.style_names,
            display: self.display.as_ref(),
            geometry: false,
            outline_sections: 1,
            picture: true,
            connection: rebuilt_connection(sheet, self.ed.work.model_path) && !self.ed.kept.rows_ride,
            connector: false,
            route: None,
            glued: [None; 2],
            text: &self.plain,
            text_native: self.text_native,
            format: self.ed.format_written(self.diff, self.n, &self.plain, self.text_native),
            picture_bytes: self.media.map(|(media, _)| &media.bytes[..]),
            expected: diacraft_doc::ShapeType::Foreign,
            name: self.n.shape.name_u.as_deref(),
            layer: layer_row,
            outline: None,
            object: self.media.is_none() && (self.object || self.link.is_none()),
        };
        // In a turned or flipped group, the turn and flips the read gives and the model lacks are carried at 0, not said to be gone.
        let said = crate::write::elements::picture::with_unsaid_cells(self.n, (read_turn, read_flips));
        let said = picture_box::without(said, self.n, &self.given);
        let (tier2, mut dia) = self.ed.extension_of(said.as_ref().unwrap_or(self.n), &native, self.tc)?;
        // The connection points are the frame's own elements, among what the frame keeps (`Editor::kept_markup`).
        if super::connection_points::picture_glue::of(self.n, self.ed.work.model_path).is_some() {
            dia.push(("glue".to_owned(), "own".to_owned()));
        }
        self.w = w;
        self.h = h;
        self.layer_text = layer_text;
        self.layer_row = layer_row;
        self.tier2 = tier2;
        self.dia = dia;
        Ok(())
    }

    /// The entry of a package: the picture's name in it (the same bytes are one entry, and a name is the save's own). A flat drawing holds the picture itself.
    /// **A frame that keeps a picture of its own** among the children the file had (a carried object's replacement: a `draw:image` naming an entry the model holds, with the bytes of the
    /// frame's picture) is written with that one: the model path writes the kept children (`kept_markup`), and makes no entry of a picture it already has. **A kept image
    /// that is another picture is no such thing**: the reader takes the picture it shows (the first it draws) out of the children it keeps, so an SVG or a PDF among them is
    /// another image of the frame, written beside it; it was once taken for the frame's own as soon as the markup that binds its prefixes was written, and the picture was left out.
    ///
    /// **An object written into a file** names the entry that its picture has in the package, which the save puts there with its own, and an object with no picture has none to name.
    fn entries(&mut self) -> Result<(), WriteError> {
        let Some((media, ty)) = self.media else { return Ok(()) };
        self.own_image = self.ed.work.model_path && self.ed.kept.image;
        // The PNG replacement of an SVG or WebP picture, unless the frame keeps the file's own after its picture.
        self.png = match self.original {
            Some(_) if !self.own_image && !self.kept_replacement => {
                Some(Arc::clone(self.ed.doc.stand_ins.png(media).ok_or(WriteError::Unsupported(WORDS_NO_STANDIN))?))
            }
            _ => None,
        };
        let in_the_file = self.n.object.as_ref().and_then(|object| object.picture.as_ref());
        self.entry = match (self.ed.pictures.as_deref_mut(), self.ed.flat) {
            _ if self.own_image => None,
            _ if in_the_file.is_some() => in_the_file.cloned(),
            (Some(book), _) => {
                // A picture of a file is written under the entry it was read from.
                let wanted =
                    self.asread.is_some().then(|| media.part.as_ref()).filter(|name| crate::write::model::shapes_as_read::entry_name_ok(name));
                let added = match wanted {
                    Some(wanted) if self.object => book.add_for_object(&media.bytes, ty, wanted, self.ed.limits, self.ed.work)?,
                    Some(wanted) => book.add_as(&media.bytes, ty, Some(wanted), self.ed.limits, self.ed.work)?,
                    None => book.add_media(media, ty, self.ed.limits, self.ed.work)?,
                };
                Some(added.to_owned())
            }
            (None, false) => return Err(WriteError::Mismatch("a new picture of a package without the book of the save's pictures")),
            (None, true) => None,
        };
        // The replacement's entry, after the original's, so that the names go in the order of the frame's images.
        self.png_entry = match (&self.png, self.ed.pictures.as_deref_mut()) {
            (Some(png), Some(book)) => {
                let png_type = picture_type(&png.bytes).ok_or(WriteError::Unsupported(WORDS_NO_STANDIN))?;
                Some(book.add_stand_in(png, png_type, self.ed.limits, self.ed.work)?.to_owned())
            }
            _ => None,
        };
        Ok(())
    }

    fn styles(&mut self) -> Result<(), WriteError> {
        let ops = std::mem::take(&mut self.ops);
        let (graphic, paragraph) = match &self.asread {
            Some(read) => {
                let ops = self.ed.frame_held(read, self.holds_text, ops)?;
                (self.ed.graphic_style((Some(read), &self.n.shape), ops, &self.dia, self.parents.graphic.as_deref())?, None)
            }
            None => {
                let (graphic, paragraph) = self.ed.new_styles_on(ops, self.holds_text, &self.dia, &self.parents)?;
                (Some(graphic), Some(paragraph))
            }
        };
        self.graphic = graphic;
        self.paragraph = paragraph;
        Ok(())
    }

    fn tag(&mut self) -> Result<(), WriteError> {
        let sheet = &*self.n.shape.sheet;
        let mut wrote = Vec::new();
        let mut tag = format!("<{0}:frame{1}", self.pfx.draw, self.pfx.declare);
        let styles = (self.graphic.as_deref(), self.paragraph.as_deref(), self.layer_text.as_deref());
        tag.push_str(&self.ed.head_attrs(crate::write::model::shapes_as_read::HeadAttrs {
            n: self.n,
            pfx: self.pfx,
            styles,
            z: self.z,
            id: self.id,
            wrote: &mut wrote,
        }));
        if self.asread.is_some() {
            tag.push_str(&self.ed.frame_attrs(
                self.asread.as_ref(),
                Kind::Picture,
                (sheet, &self.pose, self.frame_turn, false),
                self.pfx,
                &mut wrote,
            )?);
        } else {
            for (local, v) in [("width", self.w), ("height", self.h)] {
                tag.push_str(&self.pfx.attr(crate::read::values::names::Ns::Svg, local, &self.ed.length(v)?));
                wrote.push((crate::read::values::names::Ns::Svg, static_name(local)));
            }
            self.ed.place(&mut tag, &mut wrote, self.pfx, &self.pose, self.frame_turn, self.diff.height)?;
        }
        self.ed.work.charge_attribute(self.ed.limits)?;
        self.tag = tag;
        self.wrote = wrote;
        Ok(())
    }

    fn close_and_image(&mut self) -> Result<(), WriteError> {
        // The end of the `draw:image` written: the paragraphs it holds, when it holds any, and else none. A frame that writes no picture of its own (a carried object's replacement among
        // its kept children) has no place for them, and they are counted as left out.
        self.close =
            if self.in_image.is_empty() { "/>".to_owned() } else { format!(">{in_image}</{}:image>", self.pfx.draw, in_image = self.in_image) };
        if (self.own_image || (self.media.is_none() && self.link.is_none())) && !self.in_image.is_empty() {
            self.ed.kept.left_elements = self.ed.kept.left_elements.saturating_add(1);
        }
        if let Some(address) = self.link {
            self.image = linked::image(self.ed, &self.n.shape, address, self.pfx, &self.close)?;
            return Ok(());
        }
        let Some((media, ty)) = self.media else { return Ok(()) };
        self.image = match &self.entry {
            None if self.own_image => String::new(),
            // The `xlink` prefix is declared on the element: the part's own binding is not assumed, and the declaration is never wrong where it is.
            // A picture of a file has the attributes its element had, and the replacement of an object the form of its reference LibreOffice writes.
            Some(name) if self.asread.is_some() => {
                let href = if name.starts_with("ObjectReplacements/") { format!("./{name}") } else { name.clone() };
                let (attrs, left) = crate::write::model::shapes_as_read::image_attrs(&self.n.shape, self.pfx);
                self.ed.kept.left_attrs = self.ed.kept.left_attrs.saturating_add(left);
                format!(
                    "<{0}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{1}\"{2}{close}",
                    self.pfx.draw,
                    escape_value(&href, b'"'),
                    attrs,
                    close = self.close
                )
            }
            Some(name) => format!(
                "<{0}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{1}\"{2} xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"{close}",
                self.pfx.draw,
                escape_value(name, b'"'),
                if self.original.is_some() { self.pfx.attr(values::names::Ns::Draw, "mime-type", ty.media) } else { String::new() },
                close = self.close
            ),
            None => self.ed.inline_image(media, self.pfx, ty.media, &self.in_image)?,
        };
        Ok(())
    }

    fn replacement(&mut self) -> Result<(), WriteError> {
        // The PNG replacement second: a consumer draws the first it can. (One in the place of an image that held the shape's words holds them too.)
        let words = if self.kept_words.stand_in { self.in_image.clone() } else { String::new() };
        self.ed.count_markup(words.len())?;
        let close = if words.is_empty() { "/>".to_owned() } else { format!(">{words}</{}:image>", self.pfx.draw) };
        self.replacement = match (&self.png, &self.png_entry) {
            (None, _) => String::new(),
            (Some(_), Some(name)) => format!(
                "<{0}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{1}\"{2} xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"{close}",
                self.pfx.draw,
                escape_value(name, b'"'),
                self.pfx.attr(crate::read::values::names::Ns::Draw, "mime-type", "image/png")
            ),
            (Some(png), None) => self.ed.inline_image(png, self.pfx, "image/png", &words)?,
        };
        Ok(())
    }

    fn finish(&mut self) -> Result<Element, WriteError> {
        let tier2_written = (!self.dia.is_empty()).then(|| Arc::new(std::mem::take(&mut self.tier2)));
        // The children the file kept (an object's element) come first: a consumer shows the first child it supports, and the replacement picture is the last resort. The
        // frame's own glue points come after its content (`KeptMarkup::after`).
        self.ed.text_style_element(&self.n.shape.sheet, &self.parents)?;
        // (The image that the check of the bytes made reads the words from, when the shape has some.)
        let image = self.kept_words.checked(!self.replacement.is_empty()).filter(|_| self.holds_text);
        self.ed.kept_tag(&mut self.tag, self.pfx)?;
        Ok((
            format!(
                "{tag}>{body}{image}{replacement}{behind}{after}</{}:frame>",
                self.pfx.draw,
                tag = self.tag,
                body = self.kept_body,
                image = self.image,
                replacement = self.replacement,
                behind = self.kept_behind,
                after = self.kept_after
            ),
            NewWrote {
                attrs: std::mem::take(&mut self.wrote),
                paras: std::mem::take(&mut self.read),
                image,
                tier2: tier2_written,
                ..NewWrote::default()
            },
        ))
    }
}

impl Editor<'_, '_> {
    /// Whether the style that a frame named in its file says a `draw:image-opacity`.
    fn holds_image_opacity(&mut self, asread: Option<&AsRead>) -> Result<bool, WriteError> {
        let Some(name) = asread.and_then(|read| read.style.as_deref()).filter(|name| !name.is_empty()) else { return Ok(false) };
        let kept = self.remainder_of(name)?;
        Ok(kept.is_some_and(|kept| kept.attrs.iter().any(|(ns, local, _)| *ns == Ns::Draw && local == "image-opacity")))
    }
}

/// A new picture: a `draw:frame` holding a `draw:image`, with its style, its layer, its name and its frame as a custom shape has, and its text in the
/// `draw:image` (`picture_words`). **In a package** the image names a new entry under `Pictures/` by its `xlink:href` and holds no data;
/// in a flat drawing it holds its base64 data. A picture the drawing only links to is an image that names its address ([`linked`]).
///
/// What the frame's native markup does not say is **tier 2** as a custom shape's is (`native_style`, `Editor::extension_of`): the cells no style attribute says,
/// the `Img` cells, a layer, the links to a master, sections beside the four connection rows the reader gives every frame. The prediction of the rebuild is a
/// picture frame's (`native::Native::picture`): the reader gives it no `Geometry` section whatever it was written with, so a model's `Geometry` is carried.
pub(super) fn picture_text(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    diff: &PageDiff,
    pfx: &Pfx,
    id: Option<&str>,
    z: Option<i64>,
    tc: &TierCtx<'_>,
) -> Result<Element, WriteError> {
    let mut picture = Picture::start(ed, n, diff, pfx, (id, z), tc)?;
    picture.place()?;
    picture.take_kept();
    picture.words()?;
    picture.style()?;
    picture.native()?;
    picture.entries()?;
    picture.styles()?;
    picture.tag()?;
    picture.close_and_image()?;
    picture.replacement()?;
    picture.finish()
}
