//! The sub-process pages in the window: what the Subprocess buttons of the Process tab read of the drawing, when each is live and what a press of one does.
//!
//! The answers of `process.subprocesses` are kept: the shapes that lead to a page, for each drawing, revision and page, and whether each command would take the selection, for each
//! selection. The marker on such a shape is `marker.rs`, the rows of Link to Existing `rows.rs`.

mod actions;
mod browse;
mod deletion;
pub(crate) mod marker;
pub(crate) mod rows;
mod ticks;
mod words;

pub(crate) use browse::Browsing;

use std::sync::Arc;

use serde_json::{Value, json};

use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::commands::refusal::english_reason;
use crate::ribbon::spec::Ctl;

/// The commands of the three buttons.
const CREATE: &str = "process.create_subprocess";
const LINK: &str = "process.link_subprocess";
const MOVE: &str = "process.move_to_subprocess";
/// The controls of the two items under Link to Existing.
const BROWSE_ITEM: &str = "SubprocessBrowseToOtherDocument";
const EDIT_ITEM: &str = "SubprocessEditLink";

/// What the window keeps of the sub-process pages: none of it is the drawing's.
#[derive(Default)]
pub(crate) struct SubprocessUi {
    led: Option<(PageKey, Arc<[Led]>)>,
    asked: Option<Asked>,
    /// The pages every shape selected has a link to, for the selection they were read of.
    ticked: Option<(PageKey, Vec<u32>, Arc<[u32]>)>,
    /// Browse to Other Document, from the press until the file is taken.
    pub(crate) browsing: Option<Browsing>,
    /// A press on a marker, until the button is let go.
    pub(crate) pressed: Option<marker::Pressed>,
}

/// A shape that leads to a sub-process page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Led {
    pub id: u32,
    /// The name of the page it leads to.
    pub name: String,
    /// The name of the row of its link.
    pub link: String,
}

/// What `process.subprocesses` answered of a selection.
struct Asked {
    page: PageKey,
    ids: Vec<u32>,
    /// Why each command would not take the selection; `None` for the one that would.
    create: Option<String>,
    link: Option<String>,
    move_out: Option<String>,
    /// Whether the one shape selected has a hyperlink, which Edit Link needs.
    editable: bool,
}

/// The window's generation, the session's revision and a page: what the shapes that lead somewhere were read of.
type PageKey = (u64, u64, u32);

impl DiacraftApp {
    /// Reads what the buttons say of the selection, when the drawing, the page or the selection is another than the one read. Called before the ribbon is drawn.
    pub(crate) fn refresh_subprocess_view(&mut self) {
        let Some(page) = self.current_page().filter(|_| self.session.document().is_some()) else {
            self.ui.subprocess.asked = None;
            return;
        };
        let key = (self.ui.generation, self.session.revision(), page);
        // Shapes selected on a page that is not on view are no longer selected when it is shown.
        let on_view = self.ui.edit.selection_page() == Some(page);
        let now: &[u32] = if on_view { self.ui.edit.selection() } else { &[] };
        if self.ui.subprocess.asked.as_ref().is_some_and(|asked| asked.page == key && asked.ids == now) {
            return;
        }
        // A selection of very many shapes is asked nothing for its buttons: they are live and the command says what it does not take. The page's links are read once for a drawing and page.
        let large = self.is_large_selection();
        if large && let Some(asked) = self.ui.subprocess.asked.as_mut().filter(|asked| asked.page == key) {
            asked.ids = now.to_vec();
            (asked.create, asked.link, asked.move_out, asked.editable) = (None, None, None, false);
            return;
        }
        let ids = now.to_vec();
        let editable = self.has_one_link(page, &ids);
        let params = if large { json!({"page": page}) } else { json!({"page": page, "ids": ids}) };
        crate::work::count(|w| w.ribbon_queries += 1);
        let asked = match self.session.execute("process.subprocesses", &params) {
            Ok(answer) => {
                self.ui.subprocess.led = Some((key, led_of(&answer)));
                let why = |name: &str| answer["can"][name].as_str().map(str::to_owned);
                Asked { page: key, ids, create: why("create"), link: why("link"), move_out: why("move"), editable }
            }
            Err(e) => {
                let why = Some(english_reason(&e));
                Asked { page: key, ids, create: why.clone(), link: why.clone(), move_out: why, editable }
            }
        };
        self.ui.subprocess.asked = Some(asked);
    }

    /// The shapes of `page` that lead to a sub-process page, read once for each drawing, revision and page.
    pub(crate) fn led_shapes(&mut self, page: u32) -> Arc<[Led]> {
        let key = (self.ui.generation, self.session.revision(), page);
        if let Some((at, led)) = &self.ui.subprocess.led
            && *at == key
        {
            return Arc::clone(led);
        }
        let answer = self.session.execute("process.subprocesses", &json!({"page": page})).unwrap_or(Value::Null);
        let led = led_of(&answer);
        self.ui.subprocess.led = Some((key, Arc::clone(&led)));
        led
    }

    /// The same as last read, or none when it was read of another drawing, revision or page.
    pub(crate) fn led_kept(&self, page: u32) -> Option<&[Led]> {
        let key = (self.ui.generation, self.session.revision(), page);
        self.ui.subprocess.led.as_ref().filter(|(at, _)| *at == key).map(|(_, led)| &**led)
    }

    /// Whether the control `ctl` can be used, for those of the Subprocess group; `None` for any other.
    pub(crate) fn subprocess_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        let asked = self.ui.subprocess.asked.as_ref();
        let of = |why: fn(&Asked) -> &Option<String>| match asked {
            None => Err("no document open".to_owned()),
            Some(asked) => why(asked).clone().map_or(Ok(()), Err),
        };
        match (ctl.id, ctl.command) {
            (BROWSE_ITEM, _) => Some(of(|a| &a.link).and_then(|()| self.browse_verdict())),
            (EDIT_ITEM, _) => Some(of(|a| &a.link).and_then(|()| match asked {
                Some(asked) if asked.editable => Ok(()),
                _ => Err(diacraft_i18n::tc!("ribbon", "Select one shape that has a link.").to_owned()),
            })),
            (_, Some(CREATE)) => Some(of(|a| &a.create)),
            (_, Some(LINK)) => Some(of(|a| &a.link)),
            (_, Some(MOVE)) => Some(of(|a| &a.move_out)),
            _ => None,
        }
    }

    /// The press of a control of the Subprocess group that runs more than its command; `false` for any other.
    pub(crate) fn subprocess_press(&mut self, ctl: &Ctl) -> bool {
        match (ctl.id, ctl.command) {
            (BROWSE_ITEM, _) => self.ask_browse(),
            (_, Some(CREATE)) => self.create_subprocess_page(),
            (_, Some(MOVE)) => self.move_to_subprocess_page(),
            _ => return false,
        }
        true
    }

    /// Whether the one shape selected has a hyperlink.
    fn has_one_link(&mut self, page: u32, ids: &[u32]) -> bool {
        let &[id] = ids else { return false };
        let listed = self.session.execute("hyperlink.list", &json!({"id": id, "page": page}));
        listed.ok().is_some_and(|answer| answer["links"].as_array().is_some_and(|links| !links.is_empty()))
    }
}

/// The shapes of an answer of `process.subprocesses` that lead to a page of the drawing.
fn led_of(answer: &Value) -> Arc<[Led]> {
    let shapes = answer["shapes"].as_array().into_iter().flatten();
    shapes
        .filter(|shape| shape["state"] == "page")
        .filter_map(|shape| {
            let text = |key: &str| shape[key].as_str().unwrap_or_default().to_owned();
            Some(Led { id: id_of(shape, "id")?, name: text("name"), link: text("link") })
        })
        .collect()
}
