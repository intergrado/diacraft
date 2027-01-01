//! A pretended desktop for the tests of panes in windows of their own. It gives egui the windows that a real system opens for it, with a place, a scale, input and an end, and
//! nothing shows on the screen. The program's own window is the test's harness.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use egui::{
    Context, CursorIcon, Event, ImmediateViewport, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportBuilder, ViewportCommand,
    ViewportEvent, ViewportId, ViewportIdPair, ViewportInfo,
};

use egui::epaint::{ClippedPrimitive, Primitive};
use egui_kittest::{Harness, TestRenderer as _};

use diacraft_ui_egui::DiacraftApp;

use super::{Rest, Window};
use crate::stencils::stencils::{Textures, paint};

/// The desktop, which the test and egui share.
pub(crate) struct Desktop(Rc<RefCell<Desk>>);

/// What the desktop does and holds.
struct Desk {
    /// The system says where windows are and takes places for them. Wayland does neither.
    places: bool,
    /// The system opens no window.
    refuses: bool,
    /// The scale of the screen that new windows open on.
    scale: f32,
    /// How far below the place it asks for each window stands, in pixels of the desktop.
    lower: f32,
    /// Where the system puts each window whatever place it asks for: another screen, or one with no room.
    placed: Option<Pos2>,
    frames: BTreeMap<ViewportId, Frame>,
    /// Where the textures of the windows are kept, for a test that paints them for a person to look at.
    textures: Option<Textures>,
}

/// One window of the desktop.
struct Frame {
    builder: ViewportBuilder,
    /// Where it is, in pixels of the desktop.
    rect: Rect,
    scale: f32,
    focused: bool,
    /// The desktop's own Close was pressed.
    closing: bool,
    events: Vec<Event>,
    sent: Vec<ViewportCommand>,
    cursor: CursorIcon,
    /// The pass of the program's window in which it was drawn last.
    pass: u64,
    /// What it showed then, while the textures are kept.
    painted: Vec<ClippedPrimitive>,
    /// The words it showed then.
    words: Vec<String>,
}

impl Desktop {
    /// The window of `app`, `size` points large with its corner at `corner`, on a desktop that `set` has made act as the test wants before the window opens.
    pub(crate) fn with_window_on(app: DiacraftApp, size: [f32; 2], corner: Pos2, set: impl FnOnce(&Desktop)) -> (Window, Desktop) {
        Self::with_window_at(app, size, Some(corner), set)
    }

    /// Starts the program on a desktop that may leave the positions of windows unknown.
    pub(crate) fn with_window_at(app: DiacraftApp, size: [f32; 2], corner: Option<Pos2>, set: impl FnOnce(&Desktop)) -> (Window, Desktop) {
        let desktop = Desktop::set_up(corner.is_some());
        set(&desktop);
        let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).with_context_setup(|ctx| ctx.set_embed_viewports(false));
        let mut w = builder.build_eframe(|_| super::for_a_test(app));
        program(&mut w, |info| info.inner_rect = corner.map(|corner| Rect::from_min_size(corner, size.into())));
        w.rest();
        (w, desktop)
    }

    /// Puts a desktop under `w`, whose window has its corner at `corner`; `None` for a system that does not say where windows are.
    pub(crate) fn under(w: &mut Window, corner: Option<Pos2>) -> Desktop {
        let desktop = Desktop::set_up(corner.is_some());
        w.ctx.set_embed_viewports(false);
        let size = w.ctx.content_rect().size();
        program(w, |info| info.inner_rect = corner.map(|corner| Rect::from_min_size(corner, size)));
        w.rest();
        desktop
    }

    /// A desktop to which egui goes for its windows, and which says where they are when it `places` them.
    fn set_up(places: bool) -> Desktop {
        let desk =
            Rc::new(RefCell::new(Desk { places, refuses: false, scale: 1.0, lower: 0.0, placed: None, frames: BTreeMap::new(), textures: None }));
        let shared = Rc::clone(&desk);
        Context::set_immediate_viewport_renderer(move |ctx, viewport| draw(&shared, ctx, viewport));
        Desktop(desk)
    }

    /// Keeps what the windows show from now on, with their textures in `textures`.
    pub(crate) fn keep_pictures(&self, textures: &Textures) {
        self.0.borrow_mut().textures = Some(textures.clone());
    }

    /// The last frame of the window of `pane`, painted in software as [`paint`] paints the program's window.
    pub(crate) fn picture(&self, pane: &str) -> (usize, usize, Vec<[f32; 4]>) {
        let textures = self.0.borrow().textures.clone().expect("the pictures are kept");
        let (painted, size, scale) = self.with(pane, |frame| (frame.painted.clone(), frame.rect.size() / frame.scale, frame.scale));
        let easel = Harness::builder().with_size(size).with_pixels_per_point(scale).build_ui(move |ui| {
            for clipped in &painted {
                if let Primitive::Mesh(mesh) = &clipped.primitive {
                    ui.ctx().debug_painter().with_clip_rect(clipped.clip_rect).add(egui::Shape::mesh(mesh.clone()));
                }
            }
        });
        paint(&easel, &textures)
    }

    /// Has the windows that open from now on stand on a screen of `scale` pixels to a point.
    pub(crate) fn open_at_scale(&self, scale: f32) {
        self.0.borrow_mut().scale = scale;
    }

    /// Has the system open no window from now on, or open them again.
    pub(crate) fn refuse(&self, refuses: bool) {
        self.0.borrow_mut().refuses = refuses;
    }

    /// Has the system put each window `dots` lower than it was asked, as a frame that rounds down can.
    pub(crate) fn rounds_lower_by(&self, dots: f32) {
        self.0.borrow_mut().lower = dots;
    }

    /// Has the system put each window at `corner` whatever place it was asked, as another screen or one with no room does.
    pub(crate) fn puts_windows_at(&self, corner: Pos2) {
        self.0.borrow_mut().placed = Some(corner);
    }

    /// Whether the window of `pane` was there in the last frame.
    pub(crate) fn shows(&self, w: &Window, pane: &str) -> bool {
        let last = w.ctx.cumulative_pass_nr();
        self.0.borrow().frames.get(&id_of(pane)).is_some_and(|frame| frame.pass + 1 == last)
    }

    /// How many windows were ever opened and are remembered: none while no pane has left.
    pub(crate) fn opened(&self) -> usize {
        self.0.borrow().frames.len()
    }

    /// Where the window of `pane` is, in pixels of the desktop.
    pub(crate) fn rect(&self, pane: &str) -> Rect {
        self.with(pane, |frame| frame.rect)
    }

    /// The title the desktop shows for the window of `pane`.
    pub(crate) fn title(&self, pane: &str) -> String {
        self.with(pane, |frame| frame.builder.title.clone().unwrap_or_default())
    }

    /// The window that the window of `pane` belongs to: the system keeps it above that one, and minimizes it with it.
    pub(crate) fn owner(&self, pane: &str) -> Option<ViewportId> {
        self.with(pane, |frame| frame.builder.owner)
    }

    /// Whether the window of `pane` can be minimized without the program's.
    pub(crate) fn minimizes_alone(&self, pane: &str) -> bool {
        self.with(pane, |frame| frame.builder.minimize_button != Some(false))
    }

    /// The words that the window of `pane` showed in its last pass.
    pub(crate) fn words(&self, pane: &str) -> Vec<String> {
        self.with(pane, |frame| frame.words.clone())
    }

    /// What the window of `pane` asked of the system since the last call.
    pub(crate) fn asked(&self, pane: &str) -> Vec<ViewportCommand> {
        self.with(pane, |frame| std::mem::take(&mut frame.sent))
    }

    /// Moves the window of `pane` as the system does while its title is held: no word of the pointer comes with it.
    pub(crate) fn carry(&self, w: &mut Window, pane: &str, corner: Pos2) {
        self.with(pane, |frame| frame.rect = Rect::from_min_size(corner, frame.rect.size()));
        w.step();
    }

    /// Sizes the window of `pane` as the system does while an edge is held.
    pub(crate) fn size(&self, w: &mut Window, pane: &str, size: Vec2) {
        self.with(pane, |frame| frame.rect = Rect::from_min_size(frame.rect.min, size * frame.scale));
        w.step();
    }

    /// Presses the desktop's own Close for the window of `pane` (Alt+F4, or the taskbar's).
    pub(crate) fn close(&self, w: &mut Window, pane: &str) {
        self.with(pane, |frame| frame.closing = true);
        w.rest();
    }

    /// Asks the program's window and the window of `pane` to close in one frame.
    pub(crate) fn close_with_program(&self, w: &mut Window, pane: &str) {
        self.close_all(w, &[pane]);
    }

    /// Asks the program's window and the windows of `panes` to close in one frame, as a Mac's Quit does.
    pub(crate) fn close_all(&self, w: &mut Window, panes: &[&str]) {
        program(w, |info| info.events.push(ViewportEvent::Close));
        for pane in panes {
            self.with(pane, |frame| frame.closing = true);
        }
        w.step();
    }

    /// One frame with `event` in the window of `pane`.
    pub(crate) fn input(&self, w: &mut Window, pane: &str, event: Event) {
        self.with(pane, |frame| frame.events.push(event));
        w.step();
    }

    /// Moves the pointer to `at`, a point of the window of `pane`, and presses or lets go of the button there.
    pub(crate) fn button(&self, w: &mut Window, pane: &str, at: Pos2, pressed: bool) {
        // A press brings the window to the front.
        self.with(pane, |frame| frame.focused |= pressed);
        self.input(w, pane, Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }

    /// A click at `at`, a point of the window of `pane`.
    pub(crate) fn click(&self, w: &mut Window, pane: &str, at: Pos2) {
        for _ in 0..3 {
            self.input(w, pane, Event::PointerMoved(at));
        }
        self.button(w, pane, at, true);
        self.button(w, pane, at, false);
        w.rest();
    }

    /// A click on the control `name`, which is in the window of `pane`.
    pub(crate) fn click_on(&self, w: &mut Window, pane: &str, name: &str) {
        let element = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).clone();
        assert_eq!(element.window, Some(pane), "{name} is in the window of {pane}");
        self.click(w, pane, element.rect.center());
    }

    /// Takes hold of the title of `pane` in its own window and drags it so far that the system is asked to move the window. The button stays down.
    pub(crate) fn take_title(&self, w: &mut Window, pane: &str) {
        let name = if pane == "shapes" { "shapes.title".to_owned() } else { format!("pane.{pane}.title") };
        let title = w.state().element(&name).expect("the title is drawn").rect.center();
        for _ in 0..3 {
            self.input(w, pane, Event::PointerMoved(title));
        }
        self.button(w, pane, title, true);
        self.input(w, pane, Event::PointerMoved(title + egui::vec2(12.0, 3.0)));
        self.input(w, pane, Event::PointerMoved(title + egui::vec2(20.0, 5.0)));
    }

    /// Takes hold of `from`, a point of the window of `pane`, and carries it to `to`, a point of the program's window: the system gives the pointer to the window it pressed in, wherever it
    /// goes. The button stays down. → where that is in points of the window of `pane`.
    pub(crate) fn hold_over_the_program(&self, w: &mut Window, pane: &str, from: Pos2, to: Pos2) -> Pos2 {
        let to = self.in_window(w, pane, to);
        for _ in 0..3 {
            self.input(w, pane, Event::PointerMoved(from));
        }
        self.button(w, pane, from, true);
        for step in 1..=5 {
            self.input(w, pane, Event::PointerMoved(from + (to - from) * (step as f32 / 5.0)));
        }
        w.step();
        to
    }

    /// Carries what is held from the window of `pane` on to `to`, a point of the program's window. → where that is in points of the window of `pane`.
    pub(crate) fn hold_on(&self, w: &mut Window, pane: &str, to: Pos2) -> Pos2 {
        let to = self.in_window(w, pane, to);
        self.input(w, pane, Event::PointerMoved(to));
        w.step();
        to
    }

    /// The point of the window of `pane` that lies where `at` lies in the program's window.
    fn in_window(&self, w: &mut Window, pane: &str, at: Pos2) -> Pos2 {
        let program = w.input_mut().viewports.get(&ViewportId::ROOT).and_then(|info| info.inner_rect).expect("the program has a place").min;
        self.with(pane, |frame| ((program + at.to_vec2() - frame.rect.min) / frame.scale).to_pos2())
    }

    /// The cursor the window of `pane` asked for in its last pass.
    pub(crate) fn cursor(&self, pane: &str) -> CursorIcon {
        self.with(pane, |frame| frame.cursor)
    }

    /// A drag from `from` in the window of `pane` to `to` in the program's window, let go there.
    pub(crate) fn drag_to_the_program(&self, w: &mut Window, pane: &str, from: Pos2, to: Pos2) {
        let to = self.hold_over_the_program(w, pane, from, to);
        self.button(w, pane, to, false);
        w.rest();
    }

    /// A key press and release in the window of `pane`, then the window comes to rest.
    pub(crate) fn key(&self, w: &mut Window, pane: &str, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.input(w, pane, Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        }
        w.rest();
    }

    /// Characters typed in the window of `pane`.
    pub(crate) fn text(&self, w: &mut Window, pane: &str, text: &str) {
        self.input(w, pane, Event::Text(text.to_owned()));
        w.rest();
    }

    #[track_caller]
    fn with<T>(&self, pane: &str, f: impl FnOnce(&mut Frame) -> T) -> T {
        f(self.0.borrow_mut().frames.get_mut(&id_of(pane)).unwrap_or_else(|| panic!("{pane} has no window of its own")))
    }
}

impl Desk {
    /// The input of the next pass of the window `ids`, which is opened when it is not there, or was not drawn in the frame before.
    fn input_of(&mut self, ids: ViewportIdPair, builder: ViewportBuilder, pass: u64) -> RawInput {
        let (places, scale) = (self.places, self.scale);
        let opened = |builder: &ViewportBuilder| Frame {
            rect: Rect::from_min_size(Pos2::ZERO, builder.inner_size.unwrap_or(Vec2::splat(200.0)) * scale),
            builder: builder.clone(),
            scale,
            focused: false,
            closing: false,
            events: Vec::new(),
            sent: Vec::new(),
            cursor: CursorIcon::Default,
            pass,
            painted: Vec::new(),
            words: Vec::new(),
        };
        let frame = self.frames.entry(ids.this).or_insert_with(|| opened(&builder));
        if frame.pass + 1 < pass {
            *frame = opened(&builder);
        }
        if frame.builder.inner_size != builder.inner_size {
            frame.rect = Rect::from_min_size(frame.rect.min, builder.inner_size.unwrap_or(Vec2::splat(200.0)) * frame.scale);
        }
        frame.builder = builder;
        frame.pass = pass;
        let info = ViewportInfo {
            parent: Some(ids.parent),
            title: frame.builder.title.clone(),
            events: if std::mem::take(&mut frame.closing) { vec![ViewportEvent::Close] } else { Vec::new() },
            native_pixels_per_point: Some(frame.scale),
            inner_rect: places.then_some(frame.rect / frame.scale),
            focused: Some(frame.focused),
            minimized: Some(false),
            ..ViewportInfo::default()
        };
        RawInput {
            viewport_id: ids.this,
            viewports: [(ViewportId::ROOT, ViewportInfo::default()), (ids.this, info)].into_iter().collect(),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, frame.rect.size() / frame.scale)),
            events: std::mem::take(&mut frame.events),
            focused: frame.focused,
            predicted_dt: 1.0 / 60.0,
            ..RawInput::default()
        }
    }

    /// Does what the window `id` asked of the system in its pass.
    fn obey(&mut self, id: ViewportId, commands: Vec<ViewportCommand>, cursor: CursorIcon) {
        let (places, lower, placed) = (self.places, self.lower, self.placed);
        let Some(frame) = self.frames.get_mut(&id) else { return };
        frame.cursor = cursor;
        for command in &commands {
            match command {
                ViewportCommand::OuterPosition(at) if places => {
                    let corner = placed.unwrap_or(*at * frame.scale + Vec2::new(0.0, lower));
                    frame.rect = Rect::from_min_size(corner, frame.rect.size());
                }
                ViewportCommand::InnerSize(size) => frame.rect = Rect::from_min_size(frame.rect.min, *size * frame.scale),
                ViewportCommand::Focus => frame.focused = true,
                _ => {}
            }
        }
        frame.sent.extend(commands);
    }
}

/// Changes what the desktop says of the program's window: that it is minimized, or where it is.
pub(crate) fn program(w: &mut Window, change: impl FnOnce(&mut ViewportInfo)) {
    change(w.input_mut().viewports.entry(ViewportId::ROOT).or_default());
}

/// The id under which egui knows the window of `pane`.
fn id_of(pane: &str) -> ViewportId {
    ViewportId::from_hash_of(("pane_window", pane))
}

/// Adds the words that `shape` shows to `words`.
fn gather_words(shape: &egui::Shape, words: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => words.push(text.galley.text().to_owned()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| gather_words(shape, words)),
        _ => {}
    }
}

/// Draws one pass of a window, as eframe does for a real one.
fn draw(desk: &RefCell<Desk>, ctx: &Context, viewport: ImmediateViewport<'_>) {
    let ImmediateViewport { ids, builder, mut viewport_ui_cb } = viewport;
    if desk.borrow().refuses {
        return;
    }
    let pass = ctx.cumulative_pass_nr_for(ViewportId::ROOT);
    let input = desk.borrow_mut().input_of(ids, builder, pass);
    // Nothing is borrowed here: the window's own code runs, and could ask for another window.
    let mut output = ctx.run_ui(input, |ui| viewport_ui_cb(ui));
    let mut words = Vec::new();
    output.shapes.iter().for_each(|clipped| gather_words(&clipped.shape, &mut words));
    desk.borrow_mut().frames.entry(ids.this).and_modify(|frame| frame.words = words);
    let textures = desk.borrow().textures.clone();
    if let Some(mut textures) = textures {
        textures.handle_delta(&mut output.textures_delta);
        let painted = ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
        desk.borrow_mut().frames.entry(ids.this).and_modify(|frame| frame.painted = painted);
    }
    let own = output.viewport_output.get(&ids.this);
    let (commands, again) = own.map(|own| (own.commands.clone(), own.repaint_delay.is_zero())).unwrap_or_default();
    let cursor = output.platform_output.cursor_icon;
    output.drop_without_applying_deltas();
    desk.borrow_mut().obey(ids.this, commands, cursor);
    if again {
        // The program's frame draws the window, so a frame that the window asks for is the program's.
        ctx.request_repaint_of(ids.parent);
    }
}
