//! The handwriting face of a window with a host for its files (`hand-drawn.md`): the web build, whose module carries none. The face is asked for once in a session, when a page on
//! view, or a background under it, is handwritten, when a text on them is drawn in the face by its `Font` (it names the face, or one that it stands in for, as an Excalidraw scene's hand
//! faces do), or when a person picks it in the Font box. Until it has come each text stands in its own face.
//! When it has, it joins the window's faces and the text is laid out and drawn again: no cell changes, so the drawing is no more changed than before. A face that cannot be had is said once on
//! the status bar. A window with no host carries the face, and none of this runs. What a print or an export must wait for is in `face_waits.rs`.

use diacraft_engine::doc::{Document, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeRef};
use diacraft_fonts::standin::{key, stand_ins};
use diacraft_fonts::{FontDb, HANDWRITING_FAMILY};
use diacraft_i18n::tl;
use diacraft_render::{FaceReader, is_handwritten, with_face_reader};
use egui::Context;

use crate::app::DiacraftApp;
use crate::host::asset_host::{Asset, Bytes, Fetch};
use crate::window::font_list::{FontList, module_scan};
use crate::window::fonts::face_waits::FaceWaits;

/// The most shapes looked at for the name of the face, on the pages asked about and the backgrounds under them.
const MOST_SHAPES: usize = 100_000;

/// The face, and what the window last looked at for a reason to ask for it.
#[derive(Default)]
pub(crate) struct HandwritingFace {
    state: State,
    looked: Option<Look>,
    /// Whether the sheet last on view in the print preview needs the face.
    previewed: Option<(Look, bool)>,
    /// What waits for the face before it goes out.
    pub(crate) waits: FaceWaits,
}

/// Where the face stands.
#[derive(Default)]
enum State {
    /// Nothing has needed it.
    #[default]
    Unasked,
    /// The host is getting it.
    Asked,
    /// Here: the bytes of its file.
    Held(Bytes),
    /// It could not be had, which has been said.
    Failed,
}

/// What a drawing is looked at as: which drawing, at which revision, and which page.
type Look = (u64, u64, u32);

impl HandwritingFace {
    /// Whether the face has been asked for, whatever has come of it.
    pub(crate) fn was_asked(&self) -> bool {
        !matches!(self.state, State::Unasked)
    }

    /// The bytes of the face's file, when the window has it.
    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        match &self.state {
            State::Held(bytes) => Some(bytes.as_slice()),
            State::Unasked | State::Asked | State::Failed => None,
        }
    }

    /// Whether the face is on its way.
    pub(crate) fn coming(&self) -> bool {
        matches!(self.state, State::Asked)
    }

    /// Whether the face could not be had.
    pub(crate) fn failed(&self) -> bool {
        matches!(self.state, State::Failed)
    }
}

impl DiacraftApp {
    /// The Font box of a window with a host for its files lists the face before it is fetched. A database the program shares keeps the box it set.
    pub(crate) fn offer_handwriting(&mut self) {
        if self.ui.format.shared.is_none() {
            self.ui.format.fonts = FontList::with_scan(module_scan());
        }
    }

    /// Before a frame: the face is asked for when the page on view needs it, and put in place when it has come.
    pub(crate) fn advance_handwriting(&mut self, ctx: &Context) {
        if !self.has_asset_host() {
            return;
        }
        match self.ui.handwriting.state {
            State::Unasked => {
                if self.page_wants_handwriting() {
                    self.want_handwriting(ctx);
                }
            }
            State::Asked => self.take_handwriting(ctx),
            State::Held(_) | State::Failed => {}
        }
        if self.ui.handwriting.bytes().is_some() {
            self.release_face_waits(ctx);
        }
    }

    /// Asks for the face where it has not been asked for: a drawing needs it, or a person picked it.
    pub(crate) fn want_handwriting(&mut self, ctx: &Context) {
        if !self.has_asset_host() || !matches!(self.ui.handwriting.state, State::Unasked) {
            return;
        }
        self.ui.handwriting.state = State::Asked;
        // Until it has come the text stands in its own face. A window that draws in faces of the program that hold it is drawn without them.
        if diacraft_fonts::carried_handwriting_face().is_some() {
            self.draw_in_fetched_faces();
        }
        self.take_handwriting(ctx);
    }

    /// Whether words drawn in the face would go out without it: the window fetches it, and has not got it.
    pub(crate) fn handwriting_is_missing(&self) -> bool {
        self.has_asset_host() && self.ui.handwriting.bytes().is_none()
    }

    /// Asks for the face, again where it could not be had. → whether it is still missing.
    pub(crate) fn fetch_handwriting(&mut self, ctx: &Context) -> bool {
        if self.ui.handwriting.failed() {
            // The host lets go of the failure, so that it fetches the file again.
            self.assets.taken(Asset::Handwriting);
            self.ui.handwriting.state = State::Unasked;
        }
        self.want_handwriting(ctx);
        self.handwriting_is_missing()
    }

    /// Whether the sheet of `page` that the print preview shows needs the face. A page is looked at once for each revision.
    pub(crate) fn preview_needs_handwriting(&mut self, page: u32) -> bool {
        if !self.handwriting_is_missing() {
            return false;
        }
        let look = (self.ui.generation, self.session.revision(), page);
        if let Some((seen, needs)) = self.ui.handwriting.previewed
            && seen == look
        {
            return needs;
        }
        let needs = self.session.document().is_some_and(|doc| print_needs_handwriting(doc, &[page]));
        self.ui.handwriting.previewed = Some((look, needs));
        needs
    }

    /// Takes the host's answer, once there is one.
    fn take_handwriting(&mut self, ctx: &Context) {
        let bytes = match self.assets.get(ctx, Asset::Handwriting) {
            Fetch::Waiting => return,
            Fetch::Failed(why) => return self.lose_handwriting(&why),
            Fetch::Ready(bytes) => bytes,
        };
        self.assets.taken(Asset::Handwriting);
        if let Err(why) = readable(bytes.as_slice()) {
            return self.lose_handwriting(why);
        }
        self.ui.handwriting.state = State::Held(bytes);
        self.draw_in_fetched_faces();
        ctx.request_repaint();
    }

    /// The face cannot be had: said once, and not asked for again.
    fn lose_handwriting(&mut self, why: &str) {
        self.ui.handwriting.state = State::Failed;
        log::warn!("the handwriting typeface could not be had: {why}");
        self.set_notice(tl!("The handwriting typeface could not be loaded, so handwritten labels show in their own typeface."));
    }

    /// Whether the page on view, or a background under it, is handwritten or holds a text that names the face. A page is looked at once for each revision.
    fn page_wants_handwriting(&mut self) -> bool {
        let Some(page) = self.current_page() else { return false };
        let look = Some((self.ui.generation, self.session.revision(), page));
        if self.ui.handwriting.looked == look {
            return false;
        }
        self.ui.handwriting.looked = look;
        self.session.document().is_some_and(|doc| words_need_handwriting(doc, &[page]))
    }
}

/// Whether `bytes` are the handwriting face: no more than the asset's limit, a typeface, and of the family's name.
fn readable(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() > Asset::Handwriting.limit() {
        return Err("the file is larger than the typeface");
    }
    let mut db = FontDb::empty();
    db.add_handwriting(bytes.to_vec());
    db.handwriting().map(|_| ()).ok_or("the file is no typeface of the handwriting family")
}

/// Whether the words of one of `pages`, or of a background under it, need the face.
pub(crate) fn words_need_handwriting(doc: &Document, pages: &[u32]) -> bool {
    let pages: Vec<&Page> =
        pages.iter().flat_map(|&page| doc.page(page).into_iter().chain(doc.background_chain(page).into_iter().map(AsRef::as_ref))).collect();
    pages.iter().any(|page| is_handwritten(doc, page.id)) || with_face_reader(doc, |faces| names_the_face(faces, &pages))
}

/// Whether a print of `pages` needs the face: for their words, or for a header or footer set in it.
pub(crate) fn print_needs_handwriting(doc: &Document, pages: &[u32]) -> bool {
    let labels = doc.print_header_footer();
    let in_the_labels = labels.text.iter().flatten().any(|text| !text.is_empty()) && is_drawn_in_the_face(&labels.font_family);
    in_the_labels || words_need_handwriting(doc, pages)
}

/// Whether a text on one of `pages` is drawn in the face because of what its `Font` cell names.
fn names_the_face(faces: &FaceReader<'_, '_, '_>, pages: &[&Page]) -> bool {
    let mut waiting: Vec<(ShapeRef, &Shape)> = pages
        .iter()
        .flat_map(|page| (0u32..).zip(page.shapes.iter()).map(|(n, shape)| (ShapeRef::top(Owner::Page(page.id), n), shape.as_ref())))
        .collect();
    let mut looked = 0;
    while let Some((at, shape)) = waiting.pop() {
        // With too many shapes to look at, the face may be among them.
        if looked >= MOST_SHAPES {
            return true;
        }
        looked += 1;
        if shape.del || at.path.len() > MAX_SHAPE_DEPTH {
            continue;
        }
        waiting.extend((0u32..).zip(shape.children.iter()).map(|(n, member)| (at.child(n), member.as_ref())));
        let may_have_words = shape.text.is_some() || shape.master.is_some() || shape.master_shape.is_some();
        if may_have_words && faces.shown_fonts(&at).iter().any(|name| is_drawn_in_the_face(name)) {
            return true;
        }
    }
    false
}

/// Whether a `Font` cell that names `name` draws in the face: it is the face's name, or the face stands in for it.
fn is_drawn_in_the_face(name: &str) -> bool {
    let (asked, face) = (key(name), key(HANDWRITING_FAMILY));
    asked == face || stand_ins(&asked).contains(&face.as_str())
}
