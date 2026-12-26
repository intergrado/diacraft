//! The walk of the XML tree into plain lists ([`Raw`]), one element at a time, each known by its namespace and its local name.
//!
//! Nothing is followed while reading: a reference is kept as the id it names, with whether it names this file, and looked up once everything is read.

mod colours;
mod details;
mod diagram;
mod documentation;
mod flows;
mod nodes;
mod own;
mod process;
mod resources;
mod roots;
mod settings;

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_container::xml::El;

use crate::error::Error;
use crate::kept::Kept;
use crate::model::Of;
use crate::names::{Names, Space};
use crate::notes::class;
use crate::raw::{Owner, Raw, Ref};
use crate::schema::{Is, element};
use crate::text::Gathered;

pub(crate) use documentation::Documentation;

use details::Ids;

pub(crate) struct Reader<'a> {
    names: Names<'a>,
    /// The namespace the file's own elements are named in.
    target: Option<&'a str>,
    /// What the references of the technical details lead to.
    ids: Ids<'a>,
    raw: Raw<'a>,
    /// The ids more than one element holds.
    repeated: BTreeSet<&'a str>,
    waypoints: usize,
    /// The size of the font of each label style of the diagram that is being read, by the id of the style. `None` for a style without a usable one.
    text_sizes: HashMap<&'a str, Option<f64>>,
    /// How many rows of DiaCraft's own Shape Data were taken.
    rows: usize,
}

impl<'a> Reader<'a> {
    /// Reads the tree under `root`, whose prefixes are all known to stand for something. The settings of other programs and the technical details go into `kept`.
    pub(crate) fn read(root: &'a El, kept: Kept<'a>) -> Result<Raw<'a>, Error> {
        let target = root.attr("targetNamespace");
        let raw = Raw { kept, ..Raw::default() };
        let ids = Ids::new(root);
        let (names, repeated, text_sizes) = (Names::default(), BTreeSet::new(), HashMap::new());
        let mut reader = Reader { names, target, ids, raw, repeated, waypoints: 0, text_sizes, rows: 0 };
        reader.names.enter(root);
        reader.raw.id = reader.own(root, Owner::Other);
        reader.root_elements(root)?;
        let settings = reader.kept(root, Of::Element, "")?;
        reader.raw.settings.extend(settings);
        reader.raw.namespace = target.unwrap_or_default();
        reader.definitions(root)?;
        Ok(reader.raw)
    }

    /// Hands each element in `el` to `read` with its namespace, its own declarations in scope.
    fn children(&mut self, el: &'a El, mut read: impl FnMut(&mut Self, Space, &'a El) -> Result<(), Error>) -> Result<(), Error> {
        for child in el.elements() {
            self.names.enter(child);
            let space = self.names.space(child);
            let done = read(self, space, child);
            self.names.leave(child);
            done?;
        }
        Ok(())
    }

    /// [`Reader::children`] for the elements of the model alone. Another program's are told of by their namespace.
    fn parts(&mut self, el: &'a El, mut read: impl FnMut(&mut Self, &'a El) -> Result<(), Error>) -> Result<(), Error> {
        self.children(el, |reader, space, child| if space == Space::Model { read(reader, child) } else { Ok(()) })
    }

    /// Makes `owner` what the id of `el` names, when `el` is the first element with it. → the id, empty when it has none.
    fn own(&mut self, el: &'a El, owner: Owner) -> &'a str {
        let id = el.attr("id").map(str::trim).unwrap_or_default();
        if id.is_empty() {
            return id;
        }
        match self.raw.owners.entry(id) {
            Entry::Vacant(free) => {
                free.insert(owner);
            }
            Entry::Occupied(_) => self.repeat(id),
        }
        id
    }

    /// Counts an id that a later element holds too, once.
    fn repeat(&mut self, id: &'a str) {
        if self.repeated.insert(id) {
            self.raw.notes.add(class::ID_REPEATED, id);
        }
    }

    /// The reference `value`, which the attribute or element `attribute` holds: an id, or a name with a prefix, which names this file's element only when the prefix stands for the file's
    /// own namespace.
    fn reference(&mut self, value: Option<&'a str>, attribute: &'static str) -> Ref<'a> {
        let id = value.and_then(|value| self.names.reference(value, self.target));
        Ref { id, found: None, attribute }
    }

    /// The reference the attribute `attribute` of `el` holds, when it is there.
    fn attribute_reference(&mut self, el: &'a El, attribute: &'static str) -> Option<Ref<'a>> {
        el.attr(attribute).map(|value| self.reference(Some(value), attribute))
    }

    /// The reference that is the text of `el`.
    fn text_reference(&mut self, el: &'a El, attribute: &'static str) -> Ref<'a> {
        use diacraft_container::xml::Node;
        let value = el.children.iter().find_map(|child| match child {
            Node::Text(text) | Node::CData(text) if !text.trim().is_empty() => Some(text.as_str()),
            _ => None,
        });
        self.reference(value, attribute)
    }

    /// The text `gathered` for the element called `id`, counted when it was cut.
    fn finish(&mut self, gathered: Gathered, id: &str) -> Arc<str> {
        if gathered.is_cut {
            self.raw.notes.add(class::TEXT_CUT, id);
        }
        gathered.finish()
    }

    /// The attribute `name` of `el` as a text of the element called `id`.
    fn words(&mut self, el: &'a El, name: &str, id: &str) -> Arc<str> {
        self.text(el.attr(name).unwrap_or_default(), id)
    }

    /// `written` as a text of the element called `id`.
    fn text(&mut self, written: &str, id: &str) -> Arc<str> {
        let mut gathered = Gathered::new();
        gathered.push(written);
        self.finish(gathered, id)
    }

    /// Reads `child`, an element that the one called `holder` may hold and that no rule reads. One that is a technical detail, or that a file made of the drawing has again, is not told
    /// of. Any other is counted.
    fn other(&mut self, holder: &str, child: &'a El, documentation: &mut Documentation) {
        let mut owner = Owner::Other;
        let has_place = || element(holder).and_then(|holder| holder.child(child.local())).is_some_and(|(_, place)| place.is != Is::Left);
        match child.local() {
            "documentation" => documentation.add(child, &mut self.names),
            // The element that holds it has met what is in it (`Reader::foreign`), and the flows say again what comes in and goes out.
            "extensionElements" | "incoming" | "outgoing" => {}
            "categoryValueRef" => self.raw.notes.add(class::NOT_CARRIED, "categoryValueRef"),
            "conversationAssociation" => self.raw.passed_over = self.raw.passed_over.saturating_add(1),
            // Data associations end there, though nothing of it is drawn.
            "property" => owner = Owner::Data,
            _ if has_place() => {}
            local => {
                self.raw.notes.add(class::ELEMENT_UNSUPPORTED, local);
                owner = Owner::Dropped;
            }
        }
        self.own(child, owner);
    }
}

/// Whether the attribute `name` of `el` says yes, or `usual` when it says nothing that is one or the other.
fn flag(el: &El, name: &str, usual: bool) -> bool {
    match el.attr(name).map(str::trim) {
        Some("true" | "1") => true,
        Some("false" | "0") => false,
        _ => usual,
    }
}
