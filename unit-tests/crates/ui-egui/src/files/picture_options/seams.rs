//! What the output options card shows the tests, behind the `test-support` feature.

use diacraft_picture::Choices;
use serde_json::{Value, json};

use super::PictureCard;
use super::chosen::Pick;
use super::params::{color_word, compression_word, hex, jpeg_color_word, operation_word, pick_word, reduction_word, rotation_word, unit_word};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The card's choices and values as they stand, `null` when the card is closed.
    pub fn picture_card_state(&self) -> Value {
        let Some(card) = &self.exporting.picture.card else { return Value::Null };
        state_of(card)
    }

    /// Whether the printer's density is being asked for.
    pub fn asking_printer_density(&self) -> bool {
        self.exporting.picture.asking.is_some()
    }
}

fn state_of(card: &PictureCard) -> Value {
    let chosen = &card.chosen;
    let resolution = if chosen.resolution == Pick::Custom { &card.boxes.resolution } else { &card.shown.resolution };
    let size = if chosen.size == Pick::Custom { &card.boxes.size } else { &card.shown.size };
    let mut state = json!({
        "background": hex(chosen.common.background),
        "transparent": chosen.see_through,
        "transparent_color": hex(chosen.see_through_color),
        "rotation": rotation_word(chosen.common.rotation),
        "flip_horizontal": chosen.common.flip_horizontal,
        "flip_vertical": chosen.common.flip_vertical,
        "resolution": pick_word(chosen.resolution),
        "resolution_x": resolution[0],
        "resolution_y": resolution[1],
        "size": pick_word(chosen.size),
        "width": size[0],
        "height": size[1],
        "unit": if chosen.size == Pick::Custom { unit_word(chosen.unit) } else { "in" },
    });
    let interlace = |on: bool| if on { "interlace" } else { "noninterlace" };
    match chosen.choices {
        Choices::Png(png) => {
            state["format"] = json!("png");
            state["interlace"] = json!(interlace(png.interlace));
            state["color_format"] = json!(color_word(png.color));
            state["color_reduction"] = json!(reduction_word(png.reduction));
        }
        Choices::Jpeg(jpeg) => {
            state["format"] = json!("jpg");
            state["operation"] = json!(operation_word(jpeg.operation));
            state["color_format"] = json!(jpeg_color_word(jpeg.color));
            state["quality"] = json!(card.boxes.quality);
        }
        Choices::Gif(gif) => {
            state["format"] = json!("gif");
            state["interlace"] = json!(interlace(gif.interlace));
            state["color_reduction"] = json!(reduction_word(gif.reduction));
        }
        Choices::Tiff(tiff) => {
            state["format"] = json!("tiff");
            state["compression"] = json!(compression_word(tiff.compression));
            state["color_format"] = json!(color_word(tiff.color));
            state["color_reduction"] = json!(reduction_word(tiff.reduction));
        }
        Choices::Bmp(bmp) => {
            state["format"] = json!("bmp");
            state["compression"] = json!(if bmp.run_lengths { "rle" } else { "none" });
            state["color_format"] = json!(color_word(bmp.color));
            state["color_reduction"] = json!(reduction_word(bmp.reduction));
        }
    }
    state
}
