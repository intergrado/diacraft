//! The Japanese and Simplified Chinese faces of the window: behind every other face of each of its chains, so that no letter another face has
//! is drawn by them, and the face of the language shown first, so that a character both have takes that language's form. A desktop window has
//! both from the program; they are the program's own bytes, so egui is handed them uncopied and no admission check is made. A window with a
//! host for its assets (a browser) has the one its language needs once it is fetched (`window/i18n/fetched.rs`), and no other.

use std::sync::Arc;

use diacraft_fonts::{FontDb, carried_han_faces};
use egui::{Context, FontData, FontDefinitions, FontFamily};

use super::{strong_family, with_mac_signs};
use crate::app::DiacraftApp;
use crate::host::asset_host::HanFace;

/// The names egui holds the faces by: Japanese, then Chinese.
const NAMES: [&str; 2] = ["Han-Japanese", "Han-Chinese"];

/// How far the faces are raised, in ems. egui centres a face that is not the first of its chain in the first one's row, and these faces'
/// rows are taller than the Latin ones', so without this their baseline would stand below the Latin one. egui rounds the place to a whole pixel
/// before this is added and again after it: at 0.08, which the metrics alone ask for, some sizes came out a pixel low and their ink left the row.
const RAISE: f32 = 0.09;

/// A character both faces have, which a fetched file must hold to be taken for one of them.
const A_HAN_CHARACTER: char = '\u{4E2D}';

/// The Japanese and Chinese faces the window has, and the order they stand in.
#[derive(Debug, Default)]
pub(crate) struct HanFaces {
    /// Japanese, then Chinese: `None` for a face the window does not have.
    held: [Option<Arc<FontData>>; 2],
    /// Whether the Chinese face stands before the Japanese one.
    chinese_first: bool,
    /// The fonts installed last without these faces, to install them again when the order changes.
    installed: Option<FontDefinitions>,
    /// The pass the faces were last given to egui in: they are drawn with from the next one.
    given_in: Option<u64>,
    /// How often fonts were given to egui, and the pass the last of them was given in: what was measured with other fonts is measured again.
    given: u32,
    applied_in: Option<u64>,
}

impl HanFaces {
    /// Takes the two faces the program carries, where it carries them (`diacraft_fonts::carried_han_faces`).
    fn take_carried(&mut self) {
        for (held, bytes) in self.held.iter_mut().zip(carried_han_faces()) {
            held.get_or_insert_with(|| face_of(bytes));
        }
    }

    /// Whether the window has `face`.
    pub(crate) fn holds(&self, face: HanFace) -> bool {
        let [japanese, chinese] = &self.held;
        match face {
            HanFace::Japanese => japanese.is_some(),
            HanFace::Chinese => chinese.is_some(),
        }
    }

    /// The bytes of each face held, Japanese first, for the database the drawing is drawn in.
    pub(crate) fn bytes(&self) -> impl Iterator<Item = &[u8]> {
        self.held.iter().flatten().map(|data| (*data.font).as_ref())
    }

    /// Takes the bytes fetched for `face` and gives them to egui. `false` when they are no typeface with Han characters: egui stops on a file
    /// it cannot read, so they are read first.
    pub(crate) fn take(&mut self, ctx: &Context, face: HanFace, bytes: &[u8]) -> bool {
        if !is_han_face(bytes) {
            return false;
        }
        let [japanese, chinese] = &mut self.held;
        let held = match face {
            HanFace::Japanese => japanese,
            HanFace::Chinese => chinese,
        };
        *held = Some(tweaked(FontData::from_owned(bytes.to_vec())));
        self.given_in = Some(ctx.cumulative_pass_nr());
        self.apply(ctx);
        true
    }

    /// Whether a face taken for this window is in its fonts by now: egui takes new fonts when its next pass begins.
    pub(crate) fn drawable(&self, ctx: &Context) -> bool {
        self.given_in.is_none_or(|pass| ctx.cumulative_pass_nr() > pass)
    }

    /// Installs `definitions` with the faces held behind every other face.
    fn install(&mut self, ctx: &Context, definitions: FontDefinitions) {
        self.installed = Some(definitions);
        self.apply(ctx);
    }

    /// Stands the faces in the order of a language written in `scripts` (`Hans`: Chinese first), and installs the fonts again if it changed.
    fn follow(&mut self, ctx: &Context, scripts: &[&str]) {
        let chinese_first = HanFace::of_scripts(scripts) == Some(HanFace::Chinese);
        if chinese_first != self.chinese_first {
            self.chinese_first = chinese_first;
            self.apply(ctx);
        }
    }

    fn apply(&mut self, ctx: &Context) {
        if let Some(definitions) = &self.installed {
            ctx.set_fonts(self.behind(definitions.clone()));
            self.given = self.given.wrapping_add(1);
            self.applied_in = Some(ctx.cumulative_pass_nr());
        }
    }

    /// Which fonts a measurement made now is made with: the count of the fonts given to egui so far, and whether egui draws with the last of them yet.
    pub(crate) fn measuring_with(&self, ctx: &Context) -> (u32, bool) {
        (self.given, self.applied_in.is_none_or(|pass| ctx.cumulative_pass_nr() > pass))
    }

    /// `definitions` with each face held at the end of the proportional, strong and monospace chains.
    fn behind(&self, mut definitions: FontDefinitions) -> FontDefinitions {
        let [japanese, chinese] = &self.held;
        let [japanese_name, chinese_name] = NAMES;
        let mut order = [(japanese_name, japanese), (chinese_name, chinese)];
        if self.chinese_first {
            order.reverse();
        }
        for (name, face) in order {
            let Some(face) = face else { continue };
            definitions.font_data.insert(name.to_owned(), Arc::clone(face));
            for family in [FontFamily::Proportional, strong_family(), FontFamily::Monospace] {
                definitions.families.entry(family).or_default().push(name.to_owned());
            }
        }
        definitions
    }
}

impl DiacraftApp {
    /// Installs the window's fonts: `definitions`, then on a Mac the signs of its keys, then the Japanese and Chinese faces behind all
    /// the rest. A window with a host for its assets (a browser) has no carried face.
    pub(crate) fn install_fonts(&mut self, ctx: &Context, definitions: FontDefinitions) {
        if !self.has_asset_host() {
            self.ui.language.han.take_carried();
        }
        let definitions = with_mac_signs(ctx.os(), definitions);
        self.ui.language.han.install(ctx, definitions);
    }

    /// Before a frame: the Japanese and Chinese faces stand in the order of the language the window shows.
    pub(crate) fn follow_han_order(&mut self, ctx: &Context) {
        self.resolve_language();
        let scripts = diacraft_i18n::catalogs().info(self.display_language()).scripts;
        self.ui.language.han.follow(ctx, scripts);
    }
}

/// A face of the program's bytes.
fn face_of(bytes: &'static [u8]) -> Arc<FontData> {
    tweaked(FontData::from_static(bytes))
}

/// Whether `bytes` read as a typeface with Han characters.
fn is_han_face(bytes: &[u8]) -> bool {
    let mut db = FontDb::empty();
    db.add_font_data(bytes.to_vec()).added == 1 && db.covering(&[A_HAN_CHARACTER]).is_some()
}

/// `data` not hinted and raised to the Latin baseline.
fn tweaked(mut data: FontData) -> Arc<FontData> {
    data.tweak.hinting = Some(false);
    data.tweak.y_offset_factor = -RAISE;
    Arc::new(data)
}
