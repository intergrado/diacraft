//! The window commands of pages and printing: page setup, the order and number of pages, and printing.

use diacraft_engine::{Result, shown, undo_label};
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, number, optional_text, text};
use crate::app::DiacraftApp;
use crate::canvas::page_drawing::DEFAULT_PAGE_INCHES;

/// Printing and the header and footer.
pub(super) const PRINT_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "print.set",
        label: "Print Settings",
        menu: &["File", "Print"],
        shortcut: None,
        params: "printer: text, the name of a printer in the window state's print.printers. Or `pdf` to save what would be printed as a file; copies: whole \
                 number, 1 to 999; collate: true or false; two_sided: text, default, off, long or short; color: text, color or grayscale; pages: text, what \
                 to print. It is all (Print All Pages), current (Print Current Page), view (Current View, the part of the page on view the drawing area \
                 shows), selection or custom. Selection is Print Selection, the shapes selected on the page on view, refused with nothing selected. Custom \
                 is Custom Print, the pages from `from` to `to`; from: whole number, Custom Print's first page, counted from 1 among the pages that print. \
                 Giving it chooses Custom Print; to: whole number, Custom Print's last page, at most the number of pages that print. Giving it chooses \
                 Custom Print; sheet: whole number, the sheet to show in the preview, from 1; zoom: number of percent from 25 to 400, or the text `fit`",
    },
    UiCommand {
        id: "print.start",
        label: "Print",
        menu: &["File", "Print"],
        shortcut: None,
        params: "path: text, the file to write when the destination is a PDF a program names it, and the window opens no dialog for it. Leave it out when the destination is a printer",
    },
    UiCommand {
        id: "window.headerFooter",
        label: "Edit Header & Footer",
        menu: &["File", "Print"],
        shortcut: None,
        params: "close: true to close the Edit Header & Footer dialog without sending anything, and without it the dialog opens on the drawing's print header and footer (OK sends \
                 one `file.set_print_header_footer` with what was changed, and Cancel nothing)",
    },
];

/// Adding and choosing a page.
pub(super) const PAGE_ROWS: &[UiCommand] = &[
    UiCommand { id: "window.insertPage", label: "Insert Page", menu: &["Page"], shortcut: None, params: "none" },
    UiCommand {
        id: "page.select",
        label: "Go to Page",
        menu: &["Page"],
        shortcut: None,
        params: "id: whole number, the id of the page to show (give id or to, not both). A person's change of page is an undo step, Go To Page, and a program's is not; to: text, \
                 next_page or previous_page: the tab after or before the one on view, with no wrap, whose step is Next Page or Previous Page",
    },
];

/// Page Setup.
pub(super) const PAGE_SETUP_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.pageSetup",
    label: "Page Setup",
    menu: &["Design", "Page Setup"],
    shortcut: None,
    params: "tab: text, Print Setup, Page Size, Drawing Scale, Page Properties, Layout and Routing or Alt Text. The Page Setup dialog opens on it for the page on view, and changes nothing until its \
                 OK; page: whole number, optional. The id of the page to set up instead of the page on view, or with `new` the page whose setup the added page takes; new: text, optional, background or \
                 foreground. The dialog is for a page of that type that is still to be made, named Background-N for a background page or Page-N for a foreground page, for the first N no page has. The name \
                 stays when the Type is switched. Its OK adds the page with what the dialog holds, in one undo step, where Cancel adds nothing; close: true to close the dialog without sending anything",
}];

/// Reorder Pages.
pub(super) const PAGE_ORDER_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.reorderPages",
    label: "Reorder Pages",
    menu: &["Page"],
    shortcut: Some("Cmd+Alt+P"),
    params: "close: true to close the Reorder Pages dialog, and without it the dialog opens",
}];

impl DiacraftApp {
    /// Whether the page or print command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn page_print_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "page.select" | "window.pageSetup" | "print.set" | "print.start" | "window.headerFooter" => self.drawing_verdict(),
            // The key adds a foreground page at the end from the page on view, which may be a background page (the new page then has
            // no background), so it needs a page on view, or else a foreground page.
            "window.insertPage" => self.insert_page_enabled(),
            // Putting pages in order needs two pages, as `page.move` does, and the dialog puts the pages that are not backgrounds in order (a background has no place among
            // them), so it needs two of those.
            "window.reorderPages" => self.reorder_pages_verdict(),
            _ => return None,
        })
    }

    /// Whether `window.reorderPages` can run: the drawing has two pages that are not backgrounds.
    fn reorder_pages_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("page.move")?;
        let pages = self.session().document().map_or(0, |doc| doc.pages.iter().filter(|p| !p.background).count());
        if pages < 2 { Err("the drawing has one page that is not a background".to_owned()) } else { Ok(()) }
    }

    /// Runs the page or print command `id`; `None` for an id of another area.
    pub(super) fn page_print_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "print.set" => self.print_set(p)?,
            "print.start" => self.print_start(p)?,
            "window.headerFooter" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_print_header_footer();
                } else {
                    self.open_print_header_footer();
                }
            }
            "window.insertPage" => self.insert_page_at_end()?,
            "page.select" => self.select_page_command(p)?,
            "window.pageSetup" => self.page_setup_command(p)?,
            "window.reorderPages" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.page_setup.reorder = None;
                } else {
                    self.open_reorder_pages();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// `window.pageSetup`: opens the Page Setup dialog on a tab, or closes it.
    fn page_setup_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.pageSetup";
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.close_page_setup();
            return Ok(());
        }
        let name = text(ID, p, "tab")?;
        let tab = crate::dialogs::page_setup::DialogTab::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = crate::dialogs::page_setup::DialogTab::ALL.iter().map(|t| t.name()).collect();
            bad(ID, format!("no tab `{}`; the tabs are: {}", shown(name, 32), names.join(", ")))
        })?;
        let page = match number(ID, p, "page")? {
            None => None,
            Some(n) => Some(
                u32::try_from(n as i64)
                    .ok()
                    .filter(|id| n >= 0.0 && n.fract() == 0.0 && self.session().document().is_some_and(|d| d.page(*id).is_some()))
                    .ok_or_else(|| bad(ID, "no page has that id"))?,
            ),
        };
        // A page not made yet: Insert, New Page, Background Page... sends `new: background`.
        match optional_text(ID, p, "new")? {
            None => self.open_page_setup(tab, page),
            Some(word) => {
                let kind = crate::dialogs::page_setup::NewPage::from_word(word)
                    .ok_or_else(|| bad(ID, format!("`new` is `{}`; it takes background or foreground", shown(word, 32))))?;
                self.open_new_page_setup(tab, page, kind)
            }
        }
    }

    /// Whether `window.insertPage` can run: a drawing is open and it has a page to make the new one like.
    fn insert_page_enabled(&self) -> std::result::Result<(), String> {
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        let page = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| doc.first_foreground_page().map(|p| p.id));
        if page.is_some() { Ok(()) } else { Err("the drawing has no page".to_owned()) }
    }

    /// `window.insertPage`: adds a foreground page at the end, like the page on view in its setup, and shows it. From a
    /// background page on view the new page has no background page. The selection plays no part (`add_page_like_and_show`, which Insert's New Page and Blank Page share).
    fn insert_page_at_end(&mut self) -> Result<()> {
        const ID: &str = "window.insertPage";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        self.add_page_like_and_show(page)?;
        Ok(())
    }

    /// `page.select`: the page `id`, or with `to` the tab after or before the one on view.
    fn select_page_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "page.select";
        match (number(ID, p, "id")?, optional_text(ID, p, "to")?) {
            (Some(_), Some(_)) => Err(bad(ID, "give `id` or `to`, not both")),
            (Some(id), None) => self.select_page(id),
            (None, Some(way)) => self.turn_page(way),
            (None, None) => Err(bad(ID, "missing `id` or `to`")),
        }
    }

    /// The tab after or before the one on view, in the order of the tabs and with no wrap at the ends (Ctrl+Page Down and Ctrl+Page Up).
    fn turn_page(&mut self, way: &str) -> Result<()> {
        const ID: &str = "page.select";
        let (by, name) = match way {
            "next_page" => (1_isize, undo_label::NEXT_PAGE),
            "previous_page" => (-1_isize, undo_label::PREVIOUS_PAGE),
            _ => return Err(bad(ID, "`to` must be `next_page` or `previous_page`")),
        };
        let Some(current) = self.current_page() else { return Err(bad(ID, "no document open")) };
        let Some(doc) = self.session().document() else { return Err(bad(ID, "no document open")) };
        let tabs: Vec<u32> = crate::window::page_tabs::tab_order(doc).into_iter().map(|(page, _)| page).collect();
        let at = tabs.iter().position(|page| *page == current);
        let turned = at.and_then(|at| at.checked_add_signed(by)).and_then(|at| tabs.get(at)).copied();
        if let Some(page) = turned {
            self.ui.page = Some(page);
            self.turned_page_by_keys(name);
        }
        Ok(())
    }

    fn select_page(&mut self, id: f64) -> Result<()> {
        let wanted = u32::try_from(id as i64).ok().filter(|_| id >= 0.0 && id.fract() == 0.0);
        let Some(doc) = self.session().document() else { return Err(bad("page.select", "no document open")) };
        match wanted.filter(|w| doc.page(*w).is_some()) {
            Some(page) => {
                self.ui.page = Some(page);
                Ok(())
            }
            None => Err(bad("page.select", "no page has that id")),
        }
    }

    /// The page the drawing area shows: the one chosen if the document still has it, else the first.
    pub fn current_page(&mut self) -> Option<u32> {
        let doc = self.document_on_view()?;
        let chosen = self.ui.page.filter(|p| doc.page(*p).is_some());
        // The first tab: the first foreground page, or the first page there is when every page is a background.
        let page = chosen.or_else(|| crate::window::page_tabs::tab_order(doc).first().map(|(id, _)| *id));
        self.ui.page = page;
        page
    }

    /// The size of the current page in inches.
    pub fn current_page_size(&mut self) -> (f64, f64) {
        let Some(page) = self.current_page() else { return DEFAULT_PAGE_INCHES };
        self.page_settings_now(page).map_or(DEFAULT_PAGE_INCHES, |s| s.size)
    }
}
