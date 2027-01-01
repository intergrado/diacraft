//! The attributes of an element that are details.

use super::super::roots::global_task;
use super::super::{Reader, flag};
use super::On;
use super::copy::{Copying, declarations};
use super::made::is_made_id;
use crate::error::Error;
use crate::kept::{Detail, Says, Unless, attribute_bytes, attributes_bytes};
use crate::limits::KEEP_LIMITS;
use crate::model::{Measure, Of};
use crate::names::{INSTANCE, MODEL};
use crate::schema::{Attribute, BLANKS, Form, Is, Kind};
use crate::text::says_something;

/// A `calledElement` that names an element of the file, and so is its bare id.
static CALLED: Attribute = Attribute { name: "calledElement", form: Form::Bare(Kind::Any), usual: None, is_required: false, is: Is::Detail };

/// The attribute that says the type of a condition, and what it says of one that the file does not call formal.
const TYPE: &str = "xsi:type";
const NOT_FORMAL: &str = "bpmn:tExpression";

impl<'a> Reader<'a> {
    /// Adds the attributes that are details of `on` to `found`. A blank one says nothing, and the usual value says no more than the element does without it.
    pub(super) fn attribute_details(&mut self, on: &On<'a>, found: &mut Vec<Detail<'a>>) -> Result<(), Error> {
        for (name, value) in &on.el.attrs {
            let Some(attribute) = on.element.attribute(name).filter(|_| !value.trim().is_empty()) else { continue };
            let detail = match attribute.name {
                "id" => self.id_detail(on, attribute, value)?,
                _ if on.element.detail(name).is_none() || self.is_said(on, attribute, value) => None,
                "calledElement" => self.called_detail(on, attribute, value)?,
                _ => Some(self.attribute_detail(attribute, value, on.id, Unless::Nothing)?),
            };
            found.extend(detail);
        }
        found.extend(if on.of == Of::Condition { self.type_detail(on) } else { None });
        Ok(())
    }

    /// Whether the attribute `attribute` of `on` says no more with `value` than the element does without it, or than the drawing or the writer says by itself.
    fn is_said(&mut self, on: &On<'a>, attribute: &Attribute, value: &'a str) -> bool {
        let says = |usual: &str| attribute.form.says_the_same(value, usual);
        if attribute.usual.is_some_and(says) {
            return true;
        }
        match (on.element.name, attribute.name) {
            ("process", "isExecutable") => says("false"),
            // A pool with the mark is written with 2.
            ("participantMultiplicity", "maximum") => says("2"),
            // The kind of a gateway that starts a process says it.
            ("eventBasedGateway", "eventGatewayType") => attribute.form.fits(value) && flag(on.el, "instantiate", false),
            // A process of the file is the pool's, and one that is not there is told of as a reference.
            ("participant", "processRef") => match value.trim_matches(BLANKS).split_once(':') {
                Some((prefix, _)) => self.names.binding(prefix).is_none_or(|space| Some(space) == self.target),
                None => true,
            },
            _ => false,
        }
    }

    /// The id of `on`, when the writer would make another for it. It is kept only when something that is kept names it.
    fn id_detail(&mut self, on: &On<'a>, attribute: &'static Attribute, value: &'a str) -> Result<Option<Detail<'a>>, Error> {
        let is_made = match on.of {
            Of::Definition { .. } | Of::Loop | Of::Lanes | Of::State => true,
            Of::Behind => on.element.name != "categoryValue",
            Of::Element => on.element.name == "resource",
            _ => false,
        };
        if !is_made || !attribute.form.fits(value) {
            return Ok(None);
        }
        self.attribute_detail(attribute, value, on.id, Unless::Unnamed(value.trim_matches(BLANKS))).map(Some)
    }

    /// What `on`, a call activity, calls: an element of the file by its bare id, or a word. A global task that the writer made for the call is none, for it makes it again, but for a plain one:
    /// it makes that only for a call that keeps one.
    fn called_detail(&mut self, on: &On<'a>, attribute: &'static Attribute, value: &'a str) -> Result<Option<Detail<'a>>, Error> {
        let called = self.reference(Some(value), "calledElement").id;
        let local = called.and_then(|called| self.ids.element(called)).unwrap_or_default();
        let is_task = global_task(local).is_some();
        match called.filter(|_| is_task || local == "process") {
            Some(called) if is_task && local != "globalTask" && is_made_id(called, on.id, "_called") => Ok(None),
            Some(called) => self.attribute_detail(&CALLED, called, on.id, Unless::Nothing).map(Some),
            None => self.attribute_detail(attribute, value, on.id, Unless::Nothing).map(Some),
        }
    }

    /// That the condition `on` is not called formal. The writer calls each condition formal by itself, and one that has a language or a type of answer is.
    fn type_detail(&mut self, on: &On<'a>) -> Option<Detail<'a>> {
        let is_formal = ["language", "evaluatesToTypeRef"].iter().any(|name| on.el.attr(name).is_some());
        if is_formal || !says_something(on.el, &mut self.names) {
            return None;
        }
        let said = on.el.attrs.iter().find(|(name, _)| name.contains(':') && self.names.expand(name, true) == Some((INSTANCE, "type")));
        let said = said.map_or(Some((MODEL, "tExpression")), |(_, value)| self.names.expand(value.trim_matches(BLANKS), false));
        let mut detail = Detail::new(TYPE, Unless::Nothing);
        let size = Measure::of_attribute(TYPE, NOT_FORMAL, &KEEP_LIMITS).ok();
        match said {
            Some((MODEL, "tFormalExpression")) => return None,
            Some((MODEL, "tExpression")) if size.is_some_and(|size| self.raw.kept.admits_detail(size)) => {
                let declarations = [("xmlns:bpmn", MODEL), ("xmlns:xsi", INSTANCE)].map(|(name, uri)| (name.to_owned(), uri.to_owned()));
                detail.says = Some(Says::Attribute { value: NOT_FORMAL.to_owned(), declarations: declarations.into() });
            }
            _ => detail.missed.add(on.id, "type"),
        }
        Some(detail)
    }

    /// The attribute `attribute` of the element called `id`, whose value is `value`.
    pub(super) fn attribute_detail(
        &mut self,
        attribute: &'static Attribute,
        value: &'a str,
        id: &str,
        unless: Unless<'a>,
    ) -> Result<Detail<'a>, Error> {
        let mut detail = Detail::new(attribute.name, unless);
        let mut copying = Copying::default();
        let size = Measure::of_attribute(attribute.name, value, &KEEP_LIMITS).ok().filter(|_| attribute.form.fits(value));
        let said = if size.is_some() { self.attribute_says(attribute, value, id, &mut copying) } else { None };
        let Copying { needs, names, missed, .. } = copying;
        (detail.names, detail.missed) = (names, missed);
        let kept = said.zip(declarations(needs, false)).filter(|_| size.is_some_and(|size| self.raw.kept.admits_detail(size)));
        if let Some((value, mut declarations)) = kept {
            let value = self.with_prefix(value, &mut declarations);
            self.raw.kept.charge(attribute_bytes(attribute.name, &value).saturating_add(attributes_bytes(&declarations)))?;
            detail.says = Some(Says::Attribute { value, declarations });
        } else if detail.missed.is_empty() {
            detail.missed.add(id, attribute.name);
        }
        Ok(detail)
    }

    /// What `attribute` says with `value`. What it names and needs is noted in `copying`.
    fn attribute_says(&mut self, attribute: &Attribute, value: &'a str, id: &str, copying: &mut Copying<'a>) -> Option<String> {
        match attribute.form {
            Form::Text | Form::Address | Form::Word(_) => {
                copying.needs.words(value, &mut self.names);
                Some(value.to_owned())
            }
            Form::Bare(_) | Form::Closed(_) | Form::Open(_) => self.said(value, attribute.form, (id, attribute.name), copying).map(str::to_owned),
            Form::Yes | Form::Whole | Form::Int | Form::Id => Some(value.trim_matches(BLANKS).to_owned()),
        }
    }

    /// `value` with a prefix that the file does not use, when it needs a default namespace: an attribute that stands alone cannot say what that is.
    fn with_prefix(&mut self, value: String, declarations: &mut [(String, String)]) -> String {
        let Some((name, _)) = declarations.iter_mut().find(|(name, _)| name == "xmlns") else { return value };
        let prefix = (1_u32..).map(|n| format!("ns{n}")).find(|prefix| self.names.binding(prefix).is_none()).unwrap_or_default();
        *name = format!("xmlns:{prefix}");
        format!("{prefix}:{value}")
    }
}
