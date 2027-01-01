//! The tabs of the dialog, in the order.

use diacraft_i18n::n_;

/// The tabs of the dialog, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogTab {
    PrintSetup,
    PageSize,
    DrawingScale,
    PageProperties,
    LayoutAndRouting,
    AltText,
}

impl DialogTab {
    pub const ALL: [DialogTab; 6] = [
        DialogTab::PrintSetup,
        DialogTab::PageSize,
        DialogTab::DrawingScale,
        DialogTab::PageProperties,
        DialogTab::LayoutAndRouting,
        DialogTab::AltText,
    ];

    /// The tab's label in English. The element names, the help and the commands read it; the dialog looks it up where it draws it.
    pub const fn name(self) -> &'static str {
        match self {
            DialogTab::PrintSetup => n_!("Print Setup"),
            DialogTab::PageSize => n_!("Page Size"),
            DialogTab::DrawingScale => n_!("Drawing Scale"),
            DialogTab::PageProperties => n_!("Page Properties"),
            DialogTab::LayoutAndRouting => n_!("Layout and Routing"),
            DialogTab::AltText => n_!("Alt Text"),
        }
    }

    /// The tab labelled `name`, in any case.
    pub fn from_name(name: &str) -> Option<DialogTab> {
        DialogTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}
