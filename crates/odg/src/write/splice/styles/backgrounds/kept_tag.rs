//! The attributes that the drawing keeps of an element that the save writes as a whole, on the start tag that the writer makes of it.

use std::collections::{HashMap, HashSet};

use diacraft_doc::RawAttrs;

use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{self, Need};
use crate::write::markup::scan::ScanPage;
use crate::write::splice::{WORDS_XML_CHAR, escape_value, has_bad_char};

/// What a start tag is given of the attributes that an element was read with.
#[derive(Debug, Default)]
pub(in crate::write) struct KeptTag {
    /// The namespaces that it declares for them, by prefix.
    pub declared: Vec<(String, String)>,
    pub attrs: String,
}

/// The namespaces met on one start tag, each by its number.
struct Spaces {
    numbers: HashMap<String, usize>,
    declared: Vec<(String, String)>,
}

impl KeptTag {
    /// The declarations and the attributes as text.
    pub(in crate::write) fn text(&self) -> String {
        format!("{}{}", declarations(&self.declared), self.attrs)
    }
}

impl Editor<'_, '_> {
    /// The attributes `attrs`, which the element at `page` was read with, but for those in `written` (each a namespace and a local name), which the writer says itself. One whose namespace is not known
    /// is left out, and the save says so.
    ///
    /// **The namespace of each prefix is found once**, and a name is told by the number of its namespace, so that a long one is not copied for every attribute.
    pub(in crate::write) fn kept_on_tag(
        &mut self,
        attrs: &RawAttrs,
        page: &ScanPage,
        pfx: &Pfx,
        written: &[(&'static str, &'static str)],
    ) -> Result<KeptTag, WriteError> {
        self.work.charge_steps(attrs.len().saturating_mul(2))?;
        let bytes = attrs.iter().fold(0usize, |sum, (name, value)| sum.saturating_add(name.len()).saturating_add(value.len()));
        self.work.charge_copy(bytes, self.limits)?;
        let own: HashMap<&str, &str> = attrs.iter().filter_map(|(name, uri)| Some((kept::declared_by(name)?, uri))).collect();
        // A name with no prefix is in no namespace.
        let mut spaces = Spaces { numbers: HashMap::from([(String::new(), 0)]), declared: Vec::new() };
        let mut space_of: HashMap<&str, Option<usize>> = HashMap::from([("", Some(0))]);
        let mut on_tag: HashSet<(usize, &str)> = HashSet::new();
        for (uri, local) in written {
            let next = spaces.numbers.len();
            on_tag.insert((*spaces.numbers.entry((*uri).to_owned()).or_insert(next), local));
        }
        let mut out = KeptTag::default();
        let mut left = 0usize;
        for (name, value) in attrs.iter().filter(|(name, _)| kept::declared_by(name).is_none()) {
            if !kept::is_qname(name) || has_bad_char(value) {
                return Err(WriteError::Unsupported(WORDS_XML_CHAR));
            }
            let (prefix, local) = name.split_once(':').unwrap_or(("", name));
            let space = match space_of.get(prefix) {
                Some(found) => *found,
                None => {
                    let need = self.need(page, prefix, pfx, (true, own.get(prefix).copied()));
                    let found = self.space_on_tag(prefix, need, &mut spaces)?;
                    space_of.insert(prefix, found);
                    found
                }
            };
            match space {
                None => left = left.saturating_add(1),
                Some(space) if on_tag.insert((space, local)) => {
                    self.work.charge_attribute(self.limits)?;
                    out.attrs.push_str(&format!(" {name}=\"{}\"", escape_value(value, b'"')));
                }
                Some(_) => {}
            }
        }
        if left > 0 {
            self.notes.push(crate::SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: left });
        }
        out.declared = spaces.declared;
        Ok(out)
    }

    /// The number in `spaces` of the namespace `prefix` stands for on the tag, declared there when the prefix needs it; `None` for one that is not known.
    fn space_on_tag(&mut self, prefix: &str, need: Need, spaces: &mut Spaces) -> Result<Option<usize>, WriteError> {
        let (uri, declare) = match need {
            Need::Bound(uri) => (uri, false),
            Need::Declare(uri) => (uri, true),
            Need::Unknown => return Ok(None),
        };
        self.work.charge_copy(uri.len(), self.limits)?;
        if declare {
            self.work.charge_attribute(self.limits)?;
            spaces.declared.push((prefix.to_owned(), uri.clone()));
        }
        let next = spaces.numbers.len();
        Ok(Some(*spaces.numbers.entry(uri).or_insert(next)))
    }
}

/// The text that declares `spaces`.
pub(in crate::write) fn declarations(spaces: &[(String, String)]) -> String {
    spaces.iter().map(|(prefix, uri)| format!(" xmlns:{prefix}=\"{}\"", escape_value(uri, b'"'))).collect()
}
