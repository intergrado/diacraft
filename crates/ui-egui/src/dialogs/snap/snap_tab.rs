//! The tabs of the dialog.

use diacraft_i18n::n_;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SnapTab {
    General,
    Advanced,
}

impl SnapTab {
    pub const ALL: [SnapTab; 2] = [SnapTab::General, SnapTab::Advanced];

    pub const fn name(self) -> &'static str {
        match self {
            SnapTab::General => n_!("General"),
            SnapTab::Advanced => n_!("Advanced"),
        }
    }

    pub fn from_name(name: &str) -> Option<SnapTab> {
        SnapTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The most the content of the tab is tall, in points: General holds the four boxes and the two columns of boxes, Advanced the thirteen extension lines and the six strength rows.
    pub(super) const fn content_max_h(self) -> f32 {
        match self {
            SnapTab::General => 400.0,
            SnapTab::Advanced => 500.0,
        }
    }
}
