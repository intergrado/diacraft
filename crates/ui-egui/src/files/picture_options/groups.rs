//! The four groups of the output options card: General, Transformation, Resolution and Size.

use diacraft_i18n::{tc, tl};
use diacraft_picture::{
    BmpChoices, Choices, ColorFormat, Common, Field, GifChoices, JpegChoices, JpegColor, JpegOperation, PngChoices, Reduction, Rotation, SizeUnit,
    TiffChoices, TiffCompression,
};
use egui::{Align, CornerRadius, Layout, Rect, RichText, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use super::chosen::Pick;
use super::params::{color_word, compression_word, hex, jpeg_color_word, operation_word, pick_word, reduction_word, rotation_word, unit_word};
use super::{PictureCard, PictureColour};
use crate::files::pages_choice::{Seen, words};
use crate::window::theme::{self, Tokens, size};

/// The height of a row.
const ROW: f32 = 22.0;
/// The size of a color box.
const SWATCH: egui::Vec2 = vec2(48.0, 20.0);
/// The width of a box for a number, and the most characters it takes.
const NUMBER_W: f32 = 64.0;
const NUMBER_CHARS: usize = 9;
/// The width of the list of units.
const UNIT_W: f32 = 110.0;

/// What the groups draw with: the colors, what the card names, and the widths of the column of labels and of the controls beside it.
pub(super) struct Rows<'a> {
    pub(super) t: Tokens,
    pub(super) seen: &'a mut Seen,
    pub(super) label: f32,
    pub(super) control: f32,
}

impl Rows<'_> {
    fn note(&mut self, name: &str, rect: Rect, enabled: bool) {
        self.seen.push((format!("picture.{name}"), rect, enabled));
    }

    fn heading(&self, ui: &mut Ui, text: &str) {
        ui.add_space(6.0);
        ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(self.t.text_dim));
    }

    /// A row of two columns: `left` in the column of labels, `right` beside it.
    fn columns<R>(&mut self, ui: &mut Ui, left: impl FnOnce(&mut Self, &mut Ui), right: impl FnOnce(&mut Self, &mut Ui) -> R) -> R {
        ui.horizontal(|ui| {
            let width = self.label;
            ui.allocate_ui_with_layout(vec2(width, ROW), Layout::left_to_right(Align::Center).with_main_wrap(true), |ui| {
                ui.set_width(width);
                left(self, ui);
            });
            right(self, ui)
        })
        .inner
    }

    /// A row with a label, wrapped to its column, and the control `add` draws.
    fn row<R>(&mut self, ui: &mut Ui, label: &str, add: impl FnOnce(&mut Self, &mut Ui) -> R) -> R {
        let t = self.t;
        self.columns(
            ui,
            |_, ui| {
                ui.add(egui::Label::new(words(&t, label)).wrap());
            },
            add,
        )
    }

    /// A drop-down of `rows` (value, name, words): whether the person chose another. `names` are the control's name and the one a screen reader reads.
    fn list<T: Copy + PartialEq>(
        &mut self,
        ui: &mut Ui,
        names: (&str, &str),
        value: &mut T,
        rows: &[(T, &'static str, &'static str)],
        width: f32,
    ) -> bool {
        let (name, read) = names;
        let shown = rows.iter().find(|row| row.0 == *value).map_or("", |row| row.2);
        let mut chosen = false;
        let t = self.t;
        let combo = egui::ComboBox::from_id_salt(("picture_options", name)).width(width).selected_text(words(&t, shown));
        let out = combo.show_ui(ui, |ui| {
            for (offered, word, text) in rows {
                let row = ui.selectable_label(*offered == *value, words(&t, text));
                self.note(&format!("{name}.{word}"), row.rect, true);
                if row.clicked() && *offered != *value {
                    *value = *offered;
                    chosen = true;
                }
            }
        });
        out.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, read));
        self.note(name, out.response.rect, true);
        chosen
    }

    /// A color box: whether it was pressed.
    fn swatch(&mut self, ui: &mut Ui, names: (&str, &str), color: [u8; 3], enabled: bool) -> bool {
        let (name, read) = names;
        let [r, g, b] = color;
        let response = ui.add_enabled_ui(enabled, |ui| ui.allocate_response(SWATCH, Sense::click())).inner;
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, format!("{read} {}", hex(color))));
        let fill = if enabled { theme::document_colour(r, g, b) } else { self.t.panel_fill };
        let edge = if enabled && (response.hovered() || response.has_focus()) { self.t.accent } else { self.t.input_border };
        ui.painter().rect_filled(response.rect, CornerRadius::same(3), fill);
        ui.painter().rect_stroke(response.rect, CornerRadius::same(3), Stroke::new(1.0, edge), StrokeKind::Inside);
        self.note(name, response.rect, enabled);
        response.clicked()
    }

    /// A box for a number; greyed, it shows what the choice gives.
    fn number(&mut self, ui: &mut Ui, names: (&str, &str), text: &mut String, enabled: bool) {
        let (name, read) = names;
        let edit =
            ui.add_enabled(enabled, egui::TextEdit::singleline(text).desired_width(NUMBER_W).char_limit(NUMBER_CHARS).font(theme::font(size::LABEL)));
        edit.widget_info(|| WidgetInfo::labeled(Role::TextInput, enabled, read));
        self.note(name, edit.rect, enabled);
    }

    /// The words of what is wrong under a box.
    fn refusal(&mut self, ui: &mut Ui, name: &str, text: Option<&str>) {
        let Some(text) = text else { return };
        let said = ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(self.t.notice_text)).wrap());
        self.note(&format!("error.{name}"), said.rect, true);
    }
}

/// Draws the four groups. The color box that was pressed, if one was.
pub(super) fn draw(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) -> Option<PictureColour> {
    let pressed = general(ui, rows, card);
    transformation(ui, rows, &mut card.chosen.common);
    resolution(ui, rows, card);
    picture_size(ui, rows, card);
    pressed
}

fn general(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) -> Option<PictureColour> {
    rows.heading(ui, tc!("picture.options", "General"));
    let changed = match &mut card.chosen.choices {
        Choices::Png(png) => png_rows(ui, rows, png),
        Choices::Jpeg(jpeg) => jpeg_rows(ui, rows, jpeg),
        Choices::Gif(gif) => gif_rows(ui, rows, gif),
        Choices::Tiff(tiff) => tiff_rows(ui, rows, tiff),
        Choices::Bmp(bmp) => bmp_rows(ui, rows, bmp),
    };
    if let Some(field) = changed {
        card.chosen.choices = card.chosen.choices.settle(field);
    }
    let background = card.chosen.common.background;
    let pressed = rows.row(ui, tl!("Background color"), |rows, ui| {
        rows.swatch(ui, ("background", tl!("Background color")), background, true).then_some(PictureColour::Background)
    });
    match card.chosen.choices {
        Choices::Jpeg(_) => {
            quality(ui, rows, card);
            pressed
        }
        Choices::Png(_) | Choices::Gif(_) => pressed.or(see_through(ui, rows, card)),
        Choices::Tiff(_) | Choices::Bmp(_) => pressed,
    }
}

fn png_rows(ui: &mut Ui, rows: &mut Rows<'_>, png: &mut PngChoices) -> Option<Field> {
    let data = data_format(ui, rows, &mut png.interlace);
    let color = color_list(ui, rows, &mut png.color, PngChoices::color_formats());
    let fewer = reduction_list(ui, rows, &mut png.reduction, PngChoices::reductions());
    data.or(color).or(fewer)
}

fn jpeg_rows(ui: &mut Ui, rows: &mut Rows<'_>, jpeg: &mut JpegChoices) -> Option<Field> {
    let operations: Vec<_> = JpegChoices::operations().iter().map(|&o| (o, operation_word(o), operation_text(o))).collect();
    let formats: Vec<_> = JpegChoices::color_formats().iter().map(|&c| (c, jpeg_color_word(c), jpeg_color_text(c))).collect();
    let width = rows.control;
    let operation =
        rows.row(ui, tl!("Operation"), |rows, ui| rows.list(ui, ("operation", tl!("Operation")), &mut jpeg.operation, &operations, width));
    let color = rows.row(ui, tl!("Color format"), |rows, ui| rows.list(ui, ("color_format", tl!("Color format")), &mut jpeg.color, &formats, width));
    operation.then_some(Field::Operation).or(color.then_some(Field::ColorFormat))
}

fn gif_rows(ui: &mut Ui, rows: &mut Rows<'_>, gif: &mut GifChoices) -> Option<Field> {
    let data = data_format(ui, rows, &mut gif.interlace);
    let fewer = reduction_list(ui, rows, &mut gif.reduction, GifChoices::reductions());
    data.or(fewer)
}

fn tiff_rows(ui: &mut Ui, rows: &mut Rows<'_>, tiff: &mut TiffChoices) -> Option<Field> {
    let compressions: Vec<_> = TiffChoices::compressions().iter().map(|&c| (c, compression_word(c), compression_text(c))).collect();
    let width = rows.control;
    let changed = rows.row(ui, tl!("Data compression"), |rows, ui| {
        rows.list(ui, ("compression", tl!("Data compression")), &mut tiff.compression, &compressions, width)
    });
    let color = color_list(ui, rows, &mut tiff.color, TiffChoices::color_formats());
    let fewer = reduction_list(ui, rows, &mut tiff.reduction, TiffChoices::reductions());
    changed.then_some(Field::Compression).or(color).or(fewer)
}

fn bmp_rows(ui: &mut Ui, rows: &mut Rows<'_>, bmp: &mut BmpChoices) -> Option<Field> {
    let compressions = [(false, "none", tc!("picture.options", "None")), (true, "rle", tl!("RLE"))];
    let width = rows.control;
    let changed = rows.row(ui, tl!("Data compression"), |rows, ui| {
        rows.list(ui, ("compression", tl!("Data compression")), &mut bmp.run_lengths, &compressions, width)
    });
    let color = color_list(ui, rows, &mut bmp.color, BmpChoices::color_formats());
    let fewer = reduction_list(ui, rows, &mut bmp.reduction, BmpChoices::reductions());
    changed.then_some(Field::Compression).or(color).or(fewer)
}

fn data_format(ui: &mut Ui, rows: &mut Rows<'_>, interlace: &mut bool) -> Option<Field> {
    let formats = [(true, "interlace", tl!("Interlace")), (false, "noninterlace", tl!("Non-interlace"))];
    let width = rows.control;
    let changed = rows.row(ui, tl!("Data format"), |rows, ui| rows.list(ui, ("interlace", tl!("Data format")), interlace, &formats, width));
    changed.then_some(Field::Interlace)
}

fn color_list(ui: &mut Ui, rows: &mut Rows<'_>, color: &mut ColorFormat, offered: &[ColorFormat]) -> Option<Field> {
    let formats: Vec<_> = offered.iter().map(|&c| (c, color_word(c), color_text(c))).collect();
    let width = rows.control;
    let changed = rows.row(ui, tl!("Color format"), |rows, ui| rows.list(ui, ("color_format", tl!("Color format")), color, &formats, width));
    changed.then_some(Field::ColorFormat)
}

fn reduction_list(ui: &mut Ui, rows: &mut Rows<'_>, reduction: &mut Reduction, offered: &[Reduction]) -> Option<Field> {
    let ways: Vec<_> = offered.iter().map(|&r| (r, reduction_word(r), reduction_text(r))).collect();
    let width = rows.control;
    let changed =
        rows.row(ui, tl!("Color reduction"), |rows, ui| rows.list(ui, ("color_reduction", tl!("Color reduction")), reduction, &ways, width));
    changed.then_some(Field::Reduction)
}

fn quality(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) {
    rows.row(ui, tl!("Quality"), |rows, ui| rows.number(ui, ("quality", tl!("Quality")), &mut card.boxes.quality, true));
    rows.refusal(ui, "quality", card.errors.quality);
}

/// The Transparency color box and its swatch, and the words when the type cannot show the color.
fn see_through(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) -> Option<PictureColour> {
    let t = rows.t;
    let color = card.chosen.see_through_color;
    let mut on = card.chosen.see_through;
    let pressed = rows.columns(
        ui,
        |rows, ui| {
            let check = ui.checkbox(&mut on, words(&t, tl!("Transparency color")));
            rows.note("transparent", check.rect, true);
        },
        |rows, ui| rows.swatch(ui, ("transparent_color", tl!("Transparency color")), color, card.chosen.see_through),
    );
    card.chosen.see_through = on;
    if card.chosen.see_through_cannot_show() {
        let said = tl!("A bi-level PNG shows black or white only as see-through, so the file has no see-through color.");
        let note = ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        rows.note("note.see_through", note.rect, true);
    }
    pressed.then_some(PictureColour::SeeThrough)
}

fn transformation(ui: &mut Ui, rows: &mut Rows<'_>, common: &mut Common) {
    rows.heading(ui, tl!("Transformation"));
    let turns: Vec<_> = Common::rotations().iter().map(|&r| (r, rotation_word(r), rotation_text(r))).collect();
    let width = rows.control;
    rows.row(ui, tl!("Rotation"), |rows, ui| rows.list(ui, ("rotation", tl!("Rotation")), &mut common.rotation, &turns, width));
    let t = rows.t;
    let across = ui.checkbox(&mut common.flip_horizontal, words(&t, tl!("Flip horizontal")));
    rows.note("flip_horizontal", across.rect, true);
    let down = ui.checkbox(&mut common.flip_vertical, words(&t, tl!("Flip vertical")));
    rows.note("flip_vertical", down.rect, true);
}

fn resolution(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) {
    rows.heading(ui, tl!("Resolution"));
    let width = rows.control;
    if rows.list(ui, ("resolution", tl!("Resolution")), &mut card.chosen.resolution, &picks(), width) {
        card.errors.resolution = None;
        // A custom resolution starts as what was shown.
        if card.chosen.resolution == Pick::Custom && card.boxes.resolution.iter().all(String::is_empty) {
            card.boxes.resolution = card.shown.resolution.clone();
        }
    }
    let t = rows.t;
    let custom = card.chosen.resolution == Pick::Custom;
    let mut shown = card.shown.resolution.clone();
    let text = if custom { &mut card.boxes.resolution } else { &mut shown };
    ui.horizontal_wrapped(|ui| {
        rows.number(ui, ("resolution.x", tl!("Horizontal resolution")), &mut text[0], custom);
        // i18n: The word between a width and a height, as in "800 by 600".
        ui.label(words(&t, tl!("by")));
        rows.number(ui, ("resolution.y", tl!("Vertical resolution")), &mut text[1], custom);
        ui.label(words(&t, tl!("pixels per inch")));
    });
    rows.refusal(ui, "resolution", card.errors.resolution);
}

fn picture_size(ui: &mut Ui, rows: &mut Rows<'_>, card: &mut PictureCard) {
    rows.heading(ui, tl!("Size"));
    let width = rows.control;
    if rows.list(ui, ("size", tl!("Size")), &mut card.chosen.size, &picks(), width) {
        card.errors.size = None;
        // A custom size starts as what was shown, which is in inches.
        if card.chosen.size == Pick::Custom && card.boxes.size.iter().all(String::is_empty) {
            card.boxes.size = card.shown.size.clone();
            card.chosen.unit = SizeUnit::Inches;
        }
    }
    let t = rows.t;
    let custom = card.chosen.size == Pick::Custom;
    let unit = |unit, words| (unit, unit_word(unit), words);
    let units = [unit(SizeUnit::Pixels, tl!("pixels")), unit(SizeUnit::Centimeters, tl!("centimeters")), unit(SizeUnit::Inches, tl!("inches"))];
    let mut shown = card.shown.size.clone();
    let text = if custom { &mut card.boxes.size } else { &mut shown };
    ui.horizontal_wrapped(|ui| {
        rows.number(ui, ("size.width", tl!("Width")), &mut text[0], custom);
        // i18n: The word between a width and a height, as in "800 by 600".
        ui.label(words(&t, tl!("by")));
        rows.number(ui, ("size.height", tl!("Height")), &mut text[1], custom);
        if custom {
            rows.list(ui, ("size.unit", tl!("Unit")), &mut card.chosen.unit, &units, UNIT_W);
        } else {
            ui.label(words(&t, tl!("inches")));
        }
    });
    rows.refusal(ui, "size", card.errors.size);
}

/// The four choices of a resolution and of a size.
fn picks() -> [(Pick, &'static str, &'static str); 4] {
    [Pick::Screen, Pick::Printer, Pick::Source, Pick::Custom].map(|pick| (pick, pick_word(pick), pick_text(pick)))
}

fn pick_text(pick: Pick) -> &'static str {
    match pick {
        Pick::Screen => tl!("Screen"),
        Pick::Printer => tl!("Printer"),
        Pick::Source => tl!("Source"),
        Pick::Custom => tc!("picture.options", "Custom"),
    }
}

fn color_text(color: ColorFormat) -> &'static str {
    match color {
        ColorFormat::Bilevel => tl!("Bi-level"),
        ColorFormat::Color16 => tl!("16 color"),
        ColorFormat::Color256 => tl!("256 color"),
        ColorFormat::High16 => tl!("16-bit color"),
        ColorFormat::True24 => tl!("24-bit color"),
        ColorFormat::Gray16 => tl!("16 color grayscale"),
        ColorFormat::Gray256 => tl!("256 color grayscale"),
    }
}

fn reduction_text(reduction: Reduction) -> &'static str {
    match reduction {
        Reduction::None => tc!("picture.options", "None"),
        Reduction::Adaptive => tl!("Adaptive"),
        Reduction::Diffusion => tl!("Diffusion"),
        Reduction::Halftone => tl!("Halftone"),
    }
}

fn compression_text(compression: TiffCompression) -> &'static str {
    match compression {
        TiffCompression::None => tc!("picture.options", "None"),
        TiffCompression::Group3 => tl!("Group 3"),
        TiffCompression::Packbits => tl!("Packbits"),
        TiffCompression::Group4 => tl!("Group 4"),
        TiffCompression::Lzw => tl!("LZW"),
        TiffCompression::ModifiedHuffman => tl!("Modified Huffman"),
    }
}

fn operation_text(operation: JpegOperation) -> &'static str {
    match operation {
        JpegOperation::Baseline => tl!("Baseline"),
        JpegOperation::Progressive => tl!("Progressive"),
    }
}

fn jpeg_color_text(color: JpegColor) -> &'static str {
    match color {
        JpegColor::Rgb => tl!("RGB"),
        JpegColor::Ycc => tl!("YCC"),
        JpegColor::Gray => tl!("Grayscale"),
        JpegColor::Cmyk => tl!("CMYK"),
    }
}

fn rotation_text(rotation: Rotation) -> &'static str {
    match rotation {
        Rotation::None => tc!("picture.options", "None"),
        Rotation::Left => tl!("Rotate left"),
        Rotation::Right => tl!("Rotate right"),
    }
}
