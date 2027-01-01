//! Where the browser version gets its topics: the file it asks the host for, the English one or that of the window's language, the wait for it, what is said when it does
//! not come, and reading it.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::shown;
use diacraft_help::web_pack::STILL_ENGLISH;
use diacraft_help::{Bundle, Code, MAX_BUNDLE_BYTES, Parts, catalog, from_parts};
use diacraft_i18n::tl;

use super::{Shown, Source, Standing, Topics};
use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, Fetch};

/// How long the browser version waits for the help file before the pane says it is late.
const LATE: Duration = Duration::from_secs(30);

/// A help file the browser fetched and read.
#[derive(Clone)]
pub(super) struct Fetched {
    /// The file it was: the English one or a language's.
    asset: Asset,
    bundle: Arc<Bundle>,
    /// The ids of the topics of a language's file that are still English.
    english: Arc<BTreeSet<String>>,
}

impl DiacraftApp {
    /// The help file the window's language takes: that of the language when its Help is translated, else the English one.
    fn help_asset(&self) -> Asset {
        let (code, has_help) = self.help_code();
        has_help.then_some(code).and_then(Asset::help).unwrap_or(Asset::Help)
    }

    /// Where the topics stand without asking for them: a window command answers with what it knows.
    pub(super) fn help_known_topics(&self) -> Option<Topics> {
        let asset = self.help_asset();
        if let Some(fetched) = self.ui.help.fetched.as_ref().filter(|fetched| fetched.asset == asset) {
            let shown = match (self.help_code(), asset) {
                (("en", _), _) => Shown::English,
                ((code, _), Asset::HelpIn(_)) => Shown::Packed { code, english: fetched.english.clone() },
                _ => Shown::NoHelp,
            };
            return Some(Topics { source: Source::Held(fetched.bundle.clone()), shown });
        }
        (!self.has_asset_host() && !cfg!(target_arch = "wasm32")).then(|| Topics { source: self.help_source(), shown: self.help_shown() })
    }

    /// Where the topics stand, asking the host for them where there is one.
    pub(crate) fn help_standing(&mut self, ctx: &egui::Context) -> Standing {
        if let Some(topics) = self.help_known_topics() {
            return Standing::Ready(topics);
        }
        if let Some(why) = &self.ui.help.broken {
            return Standing::Failed(why.clone());
        }
        let (asset, source) = (self.help_asset(), self.asset_source());
        match source.get(ctx, asset) {
            Fetch::Waiting => {
                let now = self.clock.now();
                let since = *self.ui.help.waiting_since.get_or_insert(now);
                let waited = now.saturating_sub(since);
                if waited >= LATE {
                    Standing::Failed(tl!("the help is taking too long to arrive").to_owned())
                } else {
                    ctx.request_repaint_after(LATE.saturating_sub(waited));
                    Standing::Loading
                }
            }
            Fetch::Failed(why) => Standing::Failed(why),
            Fetch::Ready(bytes) => match read_packed(bytes.as_slice()) {
                Ok((bundle, english)) => {
                    self.ui.help.fetched = Some(Fetched { asset, bundle: Arc::new(bundle), english: Arc::new(english) });
                    self.ui.help.waiting_since = None;
                    self.ui.help.index = None;
                    self.ui.help.results = None;
                    source.taken(asset);
                    self.help_known_topics().map_or(Standing::Loading, Standing::Ready)
                }
                Err(why) => {
                    source.taken(asset);
                    self.ui.help.broken = Some(why.clone());
                    Standing::Failed(why)
                }
            },
        }
    }

    /// Try again: the host lets the file go, and the next frame asks for it again.
    pub(crate) fn help_retry(&mut self) {
        self.ui.help.broken = None;
        self.ui.help.waiting_since = None;
        self.asset_source().taken(self.help_asset());
    }
}

/// Reads the file the browser fetched (`catalog::pack`): its topics, with the tables the program carries, and the ids that a language's file says are still English.
fn read_packed(bytes: &[u8]) -> std::result::Result<(Bundle, BTreeSet<String>), String> {
    if bytes.len() > MAX_BUNDLE_BYTES {
        return Err(tl!("the help file is larger than a help file may be").to_owned());
    }
    let damaged = || tl!("the help file is damaged").to_owned();
    let text = std::str::from_utf8(bytes).map_err(|_| damaged())?;
    let topics = catalog::unpack(text).map_err(|_| damaged())?;
    let mut english = BTreeSet::new();
    let mut named: Vec<(&str, &str)> = Vec::new();
    for (id, text) in &topics {
        if id == STILL_ENGLISH {
            english.extend(text.lines().map(str::to_owned));
        } else {
            named.push((id.as_str(), text.as_str()));
        }
    }
    let bundle = from_parts(&Parts { topics: &named, ..Parts::default() });
    // A translated title or summary may be longer than an English one may be: the page shows it whole.
    for (file, problem) in bundle.problems().iter().filter(|(_, p)| p.code != Code::HeaderLength).take(20) {
        log::warn!("help: {}: {problem}", shown(file, 80));
    }
    Ok((bundle, english))
}
