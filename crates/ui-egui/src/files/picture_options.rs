//! The output options card of Export: what a picture made of pixels asks after its file is named.
//!
//! **One card for the five types** (PNG, JPG, GIF, TIFF, BMP) with the groups General, Transformation, Resolution and Size (`groups.rs`). The lists, the first states and how one
//! choice turns another are `diacraft_picture::Choices`'s; each type keeps its last choices until the program ends (`kept.rs`). OK sends `file.export` the part the export is of and the
//! choices (`params.rs`), Cancel writes nothing, and a number out of its range is said under its box while the card stays. The card asks only: the export runs as every export does.

mod chosen;
mod groups;
mod kept;
mod params;

pub(crate) use params::{PictureType, add_scope, picture_type};

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::draw::{ClipboardPicture, copy_shapes};
use diacraft_engine::formatting::Rgb;
use diacraft_i18n::tl;
use diacraft_picture::{Choices, RasterFormat};
use egui::{Context, Id};
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::files::card_buttons::ok_cancel;
use crate::files::pages_choice::Seen;
use crate::panes::measure::regional;
use crate::window::theme::Tokens;
use chosen::Chosen;
use kept::Kept;

/// The pixels to the inch of a printer that says none.
const PRINTER_PPI: f64 = 600.0;
/// The most pixels to the inch of a screen or a printer, as the engine takes them.
const MAX_PPI: f64 = 65_535.0;
/// The longest the size of the part is measured for.
const MEASURE_WITHIN: Duration = Duration::from_secs(2);
/// The name of the work that asks the printer's driver.
const DENSITY_WORK: &str = "diacraft-printer-density";

/// The color of the card the Colors dialog is open for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PictureColour {
    Background,
    SeeThrough,
}

/// The card while it is open.
pub(crate) struct PictureCard {
    /// The file the picture is written to.
    text: String,
    /// The parameters of `file.export` but the choices: the path, the page and the part.
    params: Value,
    chosen: Chosen,
    /// What the person typed.
    boxes: Boxes,
    /// What the greyed boxes show of the choices.
    shown: Boxes,
    errors: Errors,
    /// The inches of the part, once they are measured: `Some(None)` when they could not be.
    inches: Option<Option<(f64, f64)>>,
}

/// The text of the card's boxes for numbers.
#[derive(Clone, Default)]
struct Boxes {
    quality: String,
    resolution: [String; 2],
    size: [String; 2],
}

/// What is wrong with the numbers typed, said under their boxes.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Errors {
    quality: Option<&'static str>,
    resolution: Option<&'static str>,
    size: Option<&'static str>,
}

/// The pixels to the inch of the screen the window stands on and of the printer.
#[derive(Clone, Copy)]
struct Densities {
    screen: f64,
    printer: f64,
}

/// What the window keeps of exporting pictures.
#[derive(Default)]
pub(crate) struct PictureExport {
    card: Option<PictureCard>,
    kept: Kept,
    /// The shapes selected when Export was pressed, and their page.
    selection: Option<(u32, Vec<u32>)>,
    /// The color of the card the Colors dialog is open for.
    colour_for: Option<PictureColour>,
    /// The printer's density, once its driver said it, and the thread that is asking.
    printer: Option<f64>,
    asking: Option<Receiver<Option<f64>>>,
}

impl DiacraftApp {
    /// Whether the output options card is on the screen.
    pub fn picture_card_open(&self) -> bool {
        self.exporting.picture.card.is_some()
    }

    /// Takes the shapes selected now, which the next picture holds: what is selected while the dialog of the file is up changes nothing.
    pub(crate) fn take_picture_selection(&mut self) {
        let page = self.current_page();
        let edit = &self.ui.edit;
        let selected = page.filter(|page| edit.selection_page() == Some(*page) && !edit.selection().is_empty());
        self.exporting.picture.selection = selected.map(|page| (page, edit.selection().to_vec()));
    }

    /// The shapes selected when Export was pressed, and their page.
    pub(crate) fn taken_selection(&self) -> Option<(u32, Vec<u32>)> {
        self.exporting.picture.selection.clone()
    }

    /// Adds to `params` the part a picture of the type `of` is of.
    pub(crate) fn add_picture_scope(&self, params: &mut Value, of: PictureType) {
        add_scope(params, of, self.exporting.picture.selection.as_ref());
    }

    /// Opens the card of `format` for the picture to be written at `text`, with the choices of the type's last card.
    pub(crate) fn open_picture_card(&mut self, ctx: &Context, text: &str, format: RasterFormat, params: Value) {
        let chosen = self.exporting.picture.kept.of(format);
        let text_of = |pair: Option<(f64, f64)>| pair.map(|(a, b)| [a.to_string(), b.to_string()]).unwrap_or_default();
        let quality = match chosen.choices {
            Choices::Jpeg(jpeg) => jpeg.quality.to_string(),
            _ => String::new(),
        };
        let boxes = Boxes { quality, resolution: text_of(chosen.custom_resolution), size: text_of(chosen.custom_size) };
        self.ask_printer_density(ctx);
        let (shown, errors) = (Boxes::default(), Errors::default());
        self.exporting.picture.card = Some(PictureCard { text: text.to_owned(), params, chosen, boxes, shown, errors, inches: None });
        ctx.request_repaint();
    }

    /// Closes the card with nothing written, and lets go of the file picked for it.
    pub(crate) fn close_picture_card(&mut self) {
        if let Some(card) = self.exporting.picture.card.take() {
            self.release_file(std::path::Path::new(&card.text));
        }
        if self.exporting.picture.colour_for.is_some() {
            self.close_colors_dialog();
        }
    }

    /// OK: reads the numbers, keeps the choices for the type and runs the export. A number out of its range is said and the card stays.
    fn apply_picture_card(&mut self, ctx: &Context) {
        let densities = self.densities(ctx);
        let Some(mut card) = self.exporting.picture.card.take() else { return };
        match params::take_numbers(&mut card.chosen, &card.boxes, card.inches.flatten(), densities) {
            Err(errors) => {
                card.errors = errors;
                self.exporting.picture.card = Some(card);
                ctx.request_repaint();
            }
            Ok(()) => {
                let mut sent = card.params;
                params::add_options(&mut sent, &card.chosen, densities);
                self.exporting.picture.kept.keep(card.chosen);
                self.export_run(ctx, &card.text, sent, false);
            }
        }
    }

    /// The card over the window.
    pub(crate) fn picture_options_card(&mut self, ctx: &Context, t: Tokens) {
        let densities = self.densities(ctx);
        let Some(mut card) = self.exporting.picture.card.take() else { return };
        if card.inches.is_none() {
            card.inches = Some(self.part_inches(&card.params));
        }
        card.shown = shown_of(&card, densities);
        // A dialog over the card (the Colors dialog) takes the keys.
        let (typing, covered) = (ctx.text_edit_focused(), self.ui.colors_dialog.is_some());
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(260.0, 440.0);
        let room = (screen.height() - 150.0).max(120.0);
        let (mut ok, mut cancel, mut pressed) = (false, false, None);
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("picture_options")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, title(card.chosen.choices.format()));
            crate::card_scroll(room).id_salt("picture_options_groups").show(ui, |ui| {
                let mut rows = groups::Rows { t, seen: &mut seen, label: (width * 0.4).floor(), control: (width * 0.5).floor() };
                pressed = groups::draw(ui, &mut rows, &mut card);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // The card's help button and F1 open the topic's section on the options (`help/context.rs`).
                crate::window::widgets::dialog_help(ui, "picture_options", None);
                (ok, cancel) = ok_cancel(ui, "picture", &mut seen);
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered {
            cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
            ok |= !typing && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        }
        let color = pressed.map(|which| (which, colour_of(&card.chosen, which)));
        self.exporting.picture.card = Some(card);
        if cancel {
            self.close_picture_card();
        } else if ok {
            self.apply_picture_card(ctx);
        } else if let Some((which, held)) = color {
            self.exporting.picture.colour_for = Some(which);
            self.open_picture_colour_dialog(which, held);
        }
    }

    /// Takes the color the Colors dialog gave with OK, when it was opened for the card. → whether it was.
    pub(crate) fn take_picture_colour(&mut self, Rgb(r, g, b): Rgb) -> bool {
        let (Some(which), Some(card)) = (self.exporting.picture.colour_for, self.exporting.picture.card.as_mut()) else { return false };
        match which {
            PictureColour::Background => card.chosen.common.background = [r, g, b],
            PictureColour::SeeThrough => card.chosen.see_through_color = [r, g, b],
        }
        true
    }

    /// The Colors dialog is closed: it no longer gives a color to the card.
    pub(crate) fn forget_picture_colour(&mut self) {
        self.exporting.picture.colour_for = None;
    }

    /// The pixels to the inch of the screen (96 times its scale) and of the printer.
    fn densities(&self, ctx: &Context) -> Densities {
        let scale = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or_else(|| ctx.pixels_per_point());
        let screen = 96.0 * f64::from(scale);
        let screen = if screen.is_finite() { screen.clamp(1.0, MAX_PPI) } else { 96.0 };
        Densities { screen, printer: self.exporting.picture.printer.unwrap_or(PRINTER_PPI) }
    }

    /// The size, in paper inches, of the part `params` names. `None` when nothing is drawn or it is not measured in time.
    fn part_inches(&self, params: &Value) -> Option<(f64, f64)> {
        let doc = self.session().document()?;
        let page = params["page"].as_u64().and_then(|page| u32::try_from(page).ok())?;
        let picture = match params["shapes"].as_array() {
            Some(ids) => {
                let ids: Vec<u32> = ids.iter().filter_map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok())).collect();
                copy_shapes(doc, page, &ids).ok()?.picture()?
            }
            None => ClipboardPicture::of_content(doc, page)?,
        };
        picture.exact_inches(MEASURE_WITHIN).ok()
    }

    /// Asks the printer's driver for its density, on a thread: a driver can hold its answer for a long time.
    fn ask_printer_density(&mut self, ctx: &Context) {
        let Some(service) = self.ui.print.service.clone() else { return };
        if self.exporting.picture.asking.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = self.run_in_background(DENSITY_WORK, move || {
            // A window that was closed meanwhile has nobody to tell.
            let _ = tx.send(service.resolution());
            wake.request_repaint();
        });
        if spawned.is_ok() {
            self.exporting.picture.asking = Some(rx);
        }
    }

    /// Takes the answer of the thread that asked the printer, when it has come. Runs before every frame.
    pub(crate) fn advance_printer_density(&mut self, ctx: &Context) {
        let Some(asking) = &self.exporting.picture.asking else { return };
        match asking.try_recv() {
            Ok(said) => {
                self.exporting.picture.printer = said.filter(|ppi| ppi.is_finite() && (1.0..=MAX_PPI).contains(ppi));
                self.exporting.picture.asking = None;
                ctx.request_repaint();
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(250)),
            Err(TryRecvError::Disconnected) => self.exporting.picture.asking = None,
        }
    }
}

/// What the greyed boxes show for the choices: a resolution in pixels to the inch, a size in inches.
fn shown_of(card: &PictureCard, densities: Densities) -> Boxes {
    let ppi = |value: f64| if (value - value.round()).abs() < 1e-9 { format!("{value:.0}") } else { regional(format!("{value:.2}")) };
    let (x, y) = params::given_resolution(card.chosen.resolution, densities);
    let size = card.inches.flatten().map(|inches| params::given_inches(card.chosen.size, inches, densities));
    let size = size.map(|(width, height)| [width, height].map(|side| regional(format!("{side:.3}")))).unwrap_or_default();
    Boxes { quality: String::new(), resolution: [ppi(x), ppi(y)], size }
}

/// The color a color box of the card holds.
fn colour_of(chosen: &Chosen, which: PictureColour) -> Rgb {
    let [r, g, b] = match which {
        PictureColour::Background => chosen.common.background,
        PictureColour::SeeThrough => chosen.see_through_color,
    };
    Rgb(r, g, b)
}

fn title(format: RasterFormat) -> &'static str {
    match format {
        RasterFormat::Png => tl!("PNG Output Options"),
        RasterFormat::Jpeg => tl!("JPG Output Options"),
        RasterFormat::Gif => tl!("GIF Output Options"),
        RasterFormat::Tiff => tl!("TIFF Output Options"),
        RasterFormat::Bmp => tl!("BMP Output Options"),
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/picture_options/seams.rs"]
mod seams;
