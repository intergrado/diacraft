//! The tags of an element that a text has of its file: of a field, a link, a list, an item or a paragraph.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::RawElement;

use super::{Tags, stating};
use crate::read::kept::odfdoc::OTHER;
use crate::read::values::names::Ns;
use crate::read::values::units::SERIAL_ZERO_DAY;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;

impl Editor<'_, '_> {
    /// The start and end tags of the kept element `shell` (its attributes as held, with `style` added as the attribute `(name, value)`), written where the shape is: `None` when the namespace of a
    /// prefix it uses is not known here.
    pub(super) fn shell_tags(
        &mut self,
        shell: &RawElement,
        style: Option<(String, String)>,
        page: &ScanPage,
        pfx: &Pfx,
    ) -> Result<Option<Tags>, WriteError> {
        let element = RawElement { name: Arc::clone(&shell.name), attrs: shell.attrs.clone(), children: Vec::new() };
        let mut element = self.with_names_that_lead(&element, OTHER)?.unwrap_or(element);
        // (The style of a paragraph or a run is one that the part has.)
        if let Some((name, value)) = style {
            element.attrs.push(&name, &value);
        }
        let Some((text, _, _)) = self.element_declaring(&element, page, pfx)? else {
            // A prefix the page binds nothing for: the element is not written as it was, and the save says so.
            self.texts.unbound = self.texts.unbound.saturating_add(1);
            return Ok(None);
        };
        let Some(open) = text.strip_suffix("/>") else { return Ok(None) };
        self.work.charge_attribute(self.limits)?;
        self.held_tags(Tags { open: format!("{open}>"), close: format!("</{}>", shell.name) }).map(Some)
    }

    /// The tags of a field's element: those of the file's own element (`shell`), else a bare one of the field's kind (`local`). A date the row states (`dated`) is the value the
    /// element states: the file's element as it is when it says that date already, else with that value, and a bare element states it, a time's element for a time of day alone.
    pub(super) fn field_tags(
        &mut self,
        shell: Option<&RawElement>,
        local: &str,
        dated: Option<&str>,
        page: &ScanPage,
        pfx: &Pfx,
    ) -> Result<Tags, WriteError> {
        if let Some(shell) = shell {
            let shell = match dated {
                Some(date) => {
                    self.work.charge_steps(shell.attrs.len())?;
                    let room = (shell.attrs.len() as u64).saturating_mul(64);
                    self.work.hold(room, "namespace bindings of a held field")?;
                    let stated = stating(shell, date, &pfx.text, &self.scopes);
                    self.work.release(room);
                    stated
                }
                None => Cow::Borrowed(shell),
            };
            if let Some(tags) = self.shell_tags(&shell, None, page, pfx)? {
                return Ok(tags);
            }
        }
        let (local, value) = match dated {
            Some(date) => {
                self.work.charge_attribute(self.limits)?;
                let clock = date.strip_prefix(SERIAL_ZERO_DAY);
                if local == "time" || clock.is_some() {
                    ("time", pfx.attr(Ns::Text, "time-value", clock.unwrap_or(date)))
                } else {
                    ("date", pfx.attr(Ns::Text, "date-value", date))
                }
            }
            None => (local, String::new()),
        };
        self.held_tags(Tags { open: format!("<{}:{local}{value}>", pfx.text), close: format!("</{}:{local}>", pfx.text) })
    }

    /// The tags of a `text:span` of the style `name`.
    pub(super) fn named_span_tags(&mut self, name: &str, pfx: &Pfx) -> Result<Tags, WriteError> {
        self.held_tags(Tags {
            open: format!("<{}:span{}>", pfx.text, pfx.attr(Ns::Text, "style-name", name)),
            close: format!("</{}:span>", pfx.text),
        })
    }

    /// `tags`, whose bytes are held until the paragraph they are made for is written ([`Editor::hold_markup`]).
    fn held_tags(&mut self, tags: Tags) -> Result<Tags, WriteError> {
        self.hold_markup(tags.open.len().saturating_add(tags.close.len()))?;
        Ok(tags)
    }

    /// Adds `bytes` of markup made for the paragraph being written, which is held until it is written, and refuses them once the part has no room for what is held: a long prefix or style name is in
    /// every tag, and the tags are made before the paragraph is.
    pub(super) fn hold_markup(&mut self, bytes: usize) -> Result<(), WriteError> {
        self.texts.held_markup = self.texts.held_markup.saturating_add(bytes);
        self.markup_fits(self.texts.held_markup)
    }
}
