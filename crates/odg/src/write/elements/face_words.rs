//! **The words of a group's face**, as the element written for the face holds them: made from the model, or **the paragraphs of the file's own element, byte for byte**, when
//! no edit reached the words ([`FileWords`]). What a text of the file holds and the model has no cell for (a link, a bookmark, a style of a run that DiaCraft does not read) stays with the
//! paragraphs, whatever the save does to the group round them.

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};
use diacraft_doc::{Shape, ShapeRef, Text};

use super::frame::Editor;
use super::groups::TEXT_SECTIONS;
use super::shapes::Parents;
use crate::ext::fingerprint::{Fp, plain_of, text_fp};
use crate::ext::names::Gone;
use crate::ext::{last_break, payload, tier3};
use crate::read::values::names::Ns;
use crate::write::changes::compare::FileWords;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{DRAW_URI, FO_URI, Fam, Kid, STYLE_URI, SVG_URI, ScanPage, TEXT_URI};
use crate::write::splice::WORDS_XML_CHAR;
use crate::write::splice::attrs::TagEdit;
use crate::write::styling::stylemap::{Op, Val};
use crate::write::styling::styles::Written;
use crate::write::{WriteError, WriteWork};

/// The places of the paragraph properties and of the text properties among those a style holds ([`crate::write::markup::scan::StyleDef::props`]).
const TEXT_PROPS: [usize; 2] = [1, 2];

/// The words of the save's own mistake: a face is written with no styles of the part at hand.
const NO_BOOK: WriteError = WriteError::Mismatch("a new shape without the styles of the part");

/// The words of a face of the file as a save writes them again: the paragraphs, and what gave them their look beside their own styles.
pub(in crate::write) struct KeptWords {
    /// The declarations the file's element makes on its own start tag, which the paragraphs may name the prefixes of, for the new one's.
    pub(in crate::write) declare: String,
    /// The paragraphs, the lists and the page breaks between them.
    paragraphs: String,
    /// The paragraph style the element names.
    paragraph: Option<String>,
    /// The parent of the element's own style, and that style's paragraph and text properties.
    parent: Option<String>,
    properties: String,
    /// The fingerprints of the words, when DiaCraft's data of them is on the element.
    data: Option<(Fp, Option<Fp>)>,
}

/// What the automatic style of a face gives its words beside its cells.
#[derive(Default)]
struct StyleLook {
    /// The style it names as its parent.
    parent: Option<String>,
    /// Where its paragraph and its text properties are in the part.
    properties: Vec<(usize, usize)>,
}

impl Editor<'_, '_> {
    /// The words `of_file` of the file, taken from the file's element for a new one written under the prefixes `pfx`. `None` when the save has words of the model's to write: an edit reached
    /// them, the element holds no paragraph, or **what the file says of them means another thing in the new element**: a prefix its start tag declares is one the new element is written under
    /// for another namespace, or a style of its own declares prefixes that its properties may use. **What the paragraphs and the style's properties name is named once more**: the file's element
    /// goes ([`crate::write::styling::styles::StyleBook::unit_removed`]), and its styles stay for the new one. The bytes taken are charged as copied.
    pub(in crate::write) fn kept_words(&mut self, scan: &ScanPage, of_file: Option<&FileWords>, pfx: &Pfx) -> Result<Option<KeptWords>, WriteError> {
        let Some(of_file) = of_file else { return Ok(None) };
        let old = *scan.shape(of_file.face).ok_or(WriteError::Mismatch("a shape of the model has no element in the part"))?;
        let kids = self.kids_of(&old);
        let ranges = text_ranges(self.bytes, kids);
        let looked_at = kids.len();
        self.work.charge_steps(looked_at)?;
        if ranges.is_empty() {
            return Ok(None);
        }
        let declared = declarations(self.bytes, old.open, self.work)?;
        let written = [(&pfx.draw, DRAW_URI), (&pfx.svg, SVG_URI), (&pfx.fo, FO_URI), (&pfx.style, STYLE_URI), (&pfx.text, TEXT_URI)];
        if declared.iter().any(|(prefix, uri, _)| written.iter().any(|(own, of)| *own == prefix && of != uri)) {
            return Ok(None);
        }
        let tag = TagEdit::untracked(self.bytes, old.open, old.scope, self.work)?;
        let paragraph = tag.find(&mut self.scopes, Ns::Draw, "text-style-name", self.work).map(|at| tag.text(at));
        let style = tag.find(&mut self.scopes, Ns::Draw, "style-name", self.work).map(|at| tag.text(at));
        let Some(look) = self.look_of_style(style.as_deref())? else { return Ok(None) };
        let paragraphs = self.taken(&ranges)?;
        let properties = self.taken(&look.properties)?;
        let parent = look.parent;
        if let Some(book) = self.book.as_mut() {
            for (from, to) in ranges.iter().chain(&look.properties) {
                book.unit_kept(*from, *to, self.work);
            }
            for (name, family) in [(paragraph.as_deref(), Fam::Paragraph), (parent.as_deref(), Fam::Graphic)] {
                if let Some(def) = name.and_then(|name| book.find_def(name, family)) {
                    book.add_reference(def);
                }
            }
        }
        let declare = declared.into_iter().map(|(_, _, written)| written).collect();
        Ok(Some(KeptWords { declare, paragraphs, paragraph, parent, properties, data: of_file.data }))
    }

    /// What the automatic graphic style `name` gives the words of the shape that names it beside its cells: the parent it names, and where its paragraph and its text properties are. No name, or
    /// one of no automatic style, gives nothing; `None` for a style that declares prefixes on its start tag.
    fn look_of_style(&mut self, name: Option<&str>) -> Result<Option<StyleLook>, WriteError> {
        let def = self.book.as_ref().and_then(|book| book.defs.get(book.find_def(name?, Fam::Graphic)?)).cloned();
        let Some(def) = def else { return Ok(Some(StyleLook::default())) };
        if !declarations(self.bytes, def.open, self.work)?.is_empty() {
            return Ok(None);
        }
        let tag = TagEdit::untracked(self.bytes, def.open, def.scope, self.work)?;
        let parent = tag.find(&mut self.scopes, Ns::Style, "parent-style-name", self.work).map(|at| tag.text(at));
        let properties =
            TEXT_PROPS.into_iter().filter_map(|at| def.props.get(at).copied().flatten()).map(|props| (props.open.0, props.end)).collect();
        Ok(Some(StyleLook { parent, properties }))
    }

    /// The bytes of the part in `ranges`, one after another, charged as copied before they are.
    fn taken(&mut self, ranges: &[(usize, usize)]) -> Result<String, WriteError> {
        let mut out = String::new();
        for (from, to) in ranges {
            self.work.charge_copy(to.saturating_sub(*from), self.limits)?;
            let raw = self.bytes.get(*from..*to).and_then(|raw| std::str::from_utf8(raw).ok());
            out.push_str(raw.ok_or(WriteError::Mismatch("a text of the part is not where the scan found it"))?);
        }
        Ok(out)
    }

    /// The paragraphs of the face of `group`, whose words are those of `words` (the group itself, or the figure the caller resolved for it), with DiaCraft's data of them put after `dia`: the file's
    /// own, `kept`, with the fingerprints the file's markup has, or **no data where the file's element had none** (another program's words, which its markup says whole); else the paragraphs made
    /// from the model ([`Self::face_paragraphs`]), and the data stamped by what was written.
    pub(in crate::write) fn face_words(
        &mut self,
        (group, words, at): (&Shape, Option<&Shape>, Option<&ShapeRef>),
        kept: Option<&mut KeptWords>,
        (page_at, scan): (usize, &ScanPage),
        pfx: &Pfx,
        dia: &mut Vec<(String, String)>,
    ) -> Result<String, WriteError> {
        if let Some(kept) = kept {
            if let (Some(words), Some((text, format))) = (words, kept.data) {
                let plain = words.text.as_deref().and_then(|own| plain_in_file(own, text));
                let plain = plain.ok_or(WriteError::Mismatch("the words of a group are not the ones its face has in the file"))?;
                dia.extend(self.face_words_tier2(group, words, &plain, format)?);
            }
            return Ok(std::mem::take(&mut kept.paragraphs));
        }
        let Some(words) = words else { return Ok(format!("<{}:p/>", pfx.text)) };
        let (paragraphs, plain, look) = self.face_paragraphs((words, at), scan, pfx, page_at)?;
        let format = self.face_format((page_at, group.id), &plain, look);
        dia.extend(self.face_words_tier2(group, words, &plain, format)?);
        Ok(paragraphs)
    }

    /// The names of the graphic and the paragraph style of a face: two new ones ([`Self::new_styles_on`]), or, for the words `kept` of the file, a new graphic style with the parent and the
    /// paragraph and text properties of the file's, and the paragraph style the file's element names.
    pub(in crate::write) fn face_styles(
        &mut self,
        mut ops: Vec<Op>,
        words: Option<&Shape>,
        dia: &[(String, String)],
        parents: &Parents,
        kept: Option<&KeptWords>,
    ) -> Result<(String, Option<String>), WriteError> {
        let holds_text = words.is_some();
        ops.extend(self.wrap_of_face(parents.graphic.as_deref().or(kept.and_then(|kept| kept.parent.as_deref())))?);
        let Some(kept) = kept else {
            // (Words of the file that no edit reached keep their own style.)
            if let Some(words) = words {
                self.turn_words(None, &words.sheet, (&mut ops, &mut Vec::new()))?;
            }
            let (graphic, paragraph) = self.new_styles_on(ops, holds_text, dia, parents)?;
            return Ok((graphic, Some(paragraph)));
        };
        self.note_markers(&ops);
        if holds_text {
            ops.push(Op { prop: 0, ns: Ns::Draw, local: "auto-grow-height", val: Val::Text("false".to_owned()) });
        }
        let graphic = self.book.as_mut().ok_or(NO_BOOK)?.names.next(Fam::Graphic);
        let mut attrs = Vec::new();
        let parent = parents.graphic.as_deref().or(kept.parent.as_deref());
        let text = self.new_style_with(&graphic, parent, &ops, (&[], None, kept.properties.as_str()), dia, &mut attrs)?;
        self.put_style(text)?;
        self.book.as_mut().ok_or(NO_BOOK)?.written.push(Written { name: graphic.clone(), family: Fam::Graphic, attrs, prop: 0 });
        Ok((graphic, kept.paragraph.clone()))
    }

    /// **DiaCraft's data of a face's words**: the attributes of the extension, on the face's own style, that carry the text as the model has it (its
    /// markers and its fields) and its rows (`Character`, `Paragraph`, `Tabs` and `Field`), stamped by the characters written (`plain`) and by the formatting the markup
    /// says (`format`). The reader puts them over what the face's markup gives while the characters are the ones written, and the markup's words stand once another program changed them. No `ID`
    /// rides with them: the face is no shape of the model. **A group with no text of its own shows its master's words**, and the data says so: the file read again gives it none either, and it
    /// follows a later edit of the master. The bytes made are charged as copied.
    fn face_words_tier2(&mut self, group: &Shape, w: &Shape, plain: &str, format: Option<Fp>) -> Result<Vec<(String, String)>, WriteError> {
        let own = &group.sheet;
        let text_end = last_break::left_out(w.text.as_deref(), plain);
        // (A flat drawing holds no masters.)
        let master_words = !self.flat && group.text.is_none() && (group.master.is_some() || group.master_shape.is_some());
        let mut t = payload::Tier2 { text: w.text.as_deref().cloned(), text_end, master_words, ..payload::Tier2::default() };
        // **The rows are the group's own** (`own`), and a kind of row the group has none of is said gone: the group gives the rest from its master, so the file read again gives the group the
        // rows it held, and no more (the face's markup says the merged rows, which the group made its own read back, and a save of what was read then wrote them into its entry).
        self.work.charge_steps(own.sections.len().saturating_add(TEXT_SECTIONS.len()))?;
        t.sections = own.sections.iter().filter(|s| TEXT_SECTIONS.contains(&s.name.as_str())).cloned().collect();
        for name in TEXT_SECTIONS {
            if !own.sections.iter().any(|s| s.name.as_str() == name) {
                t.gone.push(Gone::Section(diacraft_doc::SectionKey::new(name, None)));
            }
        }
        tier3::stamp_new(&mut t, plain, format, None, None, None, tier3::Written::default());
        let attrs = match payload::encode(&t) {
            Ok(Some(attrs)) => attrs,
            Ok(None) => return Err(WriteError::Unsupported(WORDS_XML_CHAR)),
            Err(words) => return Err(WriteError::Unsupported(words)),
        };
        self.work.charge_copy(attrs.iter().map(|(k, v)| k.len().saturating_add(v.len())).fold(0, usize::saturating_add), self.limits)?;
        Ok(attrs)
    }
}

/// The characters of `text` as the markup whose words have the fingerprint `held` says them: all of them, or all but the line break that ends them; `None` when that markup says others.
pub(crate) fn plain_in_file(text: &Text, held: Fp) -> Option<String> {
    let shown = last_break::shown(Some(text)).filter(|shown| text_fp(shown) == held);
    shown.or_else(|| Some(plain_of(text)).filter(|plain| text_fp(plain) == held))
}

/// The declarations the start tag `open` of `bytes` makes: the prefix (`""` for the default namespace), the URI, and the attribute as written with the white space before it.
fn declarations(bytes: &[u8], open: (usize, usize), work: &mut WriteWork) -> Result<Vec<(String, String, String)>, WriteError> {
    work.charge_attribute_bytes(open.1.saturating_sub(open.0))?;
    let mut spans: Vec<AttrSpan> = Vec::new();
    if tag_attributes(bytes, open.0, open.1, &mut spans).is_none() {
        return Err(WriteError::Mismatch("a start tag the writer cannot read the attributes of"));
    }
    let text = |from: usize, to: usize| bytes.get(from..to).and_then(|raw| std::str::from_utf8(raw).ok());
    Ok(spans
        .iter()
        .filter_map(|a| {
            let name = text(a.name.0, a.name.1)?;
            let prefix = if name == "xmlns" { "" } else { name.strip_prefix("xmlns:")? };
            let uri = crate::package::unescape(bytes.get(a.value.0..a.value.1)?);
            Some((prefix.to_owned(), uri, format!(" {}", text(a.name.0, a.end)?)))
        })
        .collect())
}

/// Where the text of a shape stands in `bytes`, from its first paragraph to the end of its last: one range when nothing but text is between them, else one for each paragraph, list and page
/// break. Each kid is a step.
fn text_ranges(bytes: &[u8], kids: &[Kid]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut apart = false;
    for kid in kids {
        let (lead, end) = match *kid {
            Kid::Para { lead, end, list: None, .. } | Kid::List { lead, end, .. } | Kid::Break { lead, end } => (lead, end),
            Kid::Para { .. } | Kid::Item { .. } => continue,
            Kid::Geometry { .. } | Kid::Alt { .. } | Kid::Glue { .. } | Kid::Child { .. } => {
                apart = true;
                continue;
            }
        };
        match out.last_mut() {
            Some(last) if !apart => last.1 = end.max(last.1),
            _ => {
                // The white space before the first of them is the element's, and no part of the text.
                let blank = bytes.get(lead..end).map_or(0, |unit| unit.iter().take_while(|b| b.is_ascii_whitespace()).count());
                out.push((lead.saturating_add(blank), end));
            }
        }
        apart = false;
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/face_words/tests.rs"]
mod tests;
