//! The tabs of the pane.

use diacraft_i18n::{n_, nc_};

/// The tabs of the pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FormatTab {
    #[default]
    FillLine,
    Effects,
    /// The Alt Text section (`alt_text.rs`): a third tab, as the area A specification pictures the pane.
    AltText,
}

impl FormatTab {
    /// The tab's name in English, as `format.options` takes it: the pane looks it up where it draws it.
    pub const fn name(self) -> &'static str {
        match self {
            FormatTab::FillLine => n_!("Fill & Line"),
            FormatTab::Effects => nc_!("ribbon", "Effects"),
            FormatTab::AltText => n_!("Alt Text"),
        }
    }

    /// The tab named `name`, in any case. **Size & Properties** is the name the Microsoft page gives the tab that holds the Alt Text section: it opens this tab, which holds
    /// that section alone (Size & Position is a pane of its own here).
    pub fn from_name(name: &str) -> Option<FormatTab> {
        let name = name.trim();
        if name.eq_ignore_ascii_case("Size & Properties") {
            return Some(FormatTab::AltText);
        }
        [FormatTab::FillLine, FormatTab::Effects, FormatTab::AltText].into_iter().find(|t| t.name().eq_ignore_ascii_case(name))
    }
}
