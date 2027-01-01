//! The tabs of the dialog: the sections that have something behind them.

use diacraft_i18n::n_;

/// The section the dialog opens on.
const WORKING: &str = n_!("Customize Ribbon");

/// The tabs of the dialog: the sections that have something behind them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OptionsTab {
    General,
    Proofing,
    /// AutoRecover's row, and on the desktop the box of the last version.
    Save,
    Language,
    CustomizeRibbon,
    Advanced,
    QuickAccess,
}

impl OptionsTab {
    /// Every tab that works, in the order of the list of sections.
    pub const ALL: &'static [OptionsTab] = &[
        OptionsTab::General,
        OptionsTab::Proofing,
        OptionsTab::Save,
        OptionsTab::Language,
        OptionsTab::Advanced,
        OptionsTab::CustomizeRibbon,
        OptionsTab::QuickAccess,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            OptionsTab::General => n_!("General"),
            OptionsTab::Proofing => n_!("Proofing"),
            OptionsTab::Save => n_!("Save"),
            OptionsTab::Language => n_!("Language"),
            OptionsTab::CustomizeRibbon => WORKING,
            OptionsTab::Advanced => n_!("Advanced"),
            OptionsTab::QuickAccess => n_!("Quick Access Toolbar"),
        }
    }

    pub fn from_name(name: &str) -> Option<OptionsTab> {
        OptionsTab::ALL.iter().copied().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/options_tab/tests.rs"]
mod tests;
