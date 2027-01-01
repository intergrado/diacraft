//! What a person sees of action tags, in both looks. With `ACTION_TAG_SHOTS` set to a folder the frames are painted there for a person to look at.

use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use super::page_tags;
use crate::edit::text::editing::{at, key};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, fast_window_at_with, move_to, run_command};

/// A page with two shapes: one with a tag beside its lower left corner and its own rows, one with a tag at its upper right.
fn session() -> Session {
    let mut page = PageBuilder::new().name("Page-1").cell_u("PageWidth", "11", "IN").cell_u("PageHeight", "8.5", "IN");
    for (id, x, at, seat) in [(1_u32, "4", ("0", "0"), ("0", "2")), (2, "7", ("2", "1"), ("2", "0"))] {
        let mut shape = ShapeBuilder::new(id);
        for (cell, value) in [("Width", "2"), ("Height", "1"), ("PinX", x), ("PinY", "4"), ("LocPinX", "1"), ("LocPinY", "0.5")] {
            shape = shape.cell_u(cell, value, "IN");
        }
        for (row, kind, x, y) in
            [(1, "MoveTo", "0", "0"), (2, "LineTo", "2", "0"), (3, "LineTo", "2", "1"), (4, "LineTo", "0", "1"), (5, "LineTo", "0", "0")]
        {
            let key = || diacraft_doc::RowKey::Ix(row);
            shape = shape.row_type("Geometry", Some(0), key(), kind).row_cell("Geometry", Some(0), key(), "X", x);
            shape = shape.row_cell("Geometry", Some(0), key(), "Y", y);
        }
        let tag = || diacraft_doc::RowKey::name("First");
        for (cell, value) in [("TagName", "Tavrin"), ("Description", "Widen the box"), ("DisplayMode", "2")] {
            shape = shape.row_cell("ActionTag", None, tag(), cell, value);
        }
        for (cell, value) in [("X", at.0), ("Y", at.1), ("XJustify", seat.0), ("YJustify", seat.1)] {
            shape = shape.row_cell("ActionTag", None, tag(), cell, value);
        }
        for (row, menu, formula) in [("Wider", "&Wider", "SETF(GETREF(Width),Width*1.25)"), ("Taller", "&Taller", "SETF(GETREF(Height),Height*1.25)")]
        {
            let key = || diacraft_doc::RowKey::name(row);
            shape = shape.row_cell("Actions", None, key(), "Menu", menu).row_cell("Actions", None, key(), "TagName", "Tavrin");
            shape = shape.row_formula("Actions", None, key(), "Action", formula, "0");
        }
        page = page.shape(shape);
    }
    let doc = DocBuilder::new().page(1, page).build();
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    session
}

fn shot(w: &Window, textures: &Textures, dir: Option<&std::path::PathBuf>, name: &str) {
    if let Some(dir) = dir {
        std::fs::create_dir_all(dir).unwrap();
        save_png(&dir.join(name), paint(w, textures));
    }
}

#[test]
fn the_buttons_their_menu_and_the_option_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("ACTION_TAG_SHOTS").map(std::path::PathBuf::from);
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_at_with(app, [1100.0, 700.0], 1.5, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "edit.select", json!({"ids": [1]}));
        let button = w.state().element("action_tag.1.First").expect("the button is drawn").rect;
        shot(&w, &textures, shots.as_ref(), &format!("buttons-{theme}.png"));
        move_to(&mut w, button.center());
        for _ in 0..90 {
            w.step();
        }
        shot(&w, &textures, shots.as_ref(), &format!("tip-{theme}.png"));
        click(&mut w, button.center());
        w.rest();
        assert!(w.state().element("menu.ShapeAction.Wider").is_some());
        shot(&w, &textures, shots.as_ref(), &format!("menu-{theme}.png"));
        // Turned: the button stays upright, at the place its point went to.
        // Escape closes the menu, and a second one clears the selection.
        for _ in 0..2 {
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        w.state_mut().execute("sheet.set_cell", &json!({"id": 1, "cell": "Angle", "formula": "30 deg"})).unwrap();
        let away = at(&w, 1.0, 1.0);
        move_to(&mut w, away);
        w.rest();
        shot(&w, &textures, shots.as_ref(), &format!("turned-{theme}.png"));
        run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
        shot(&w, &textures, shots.as_ref(), &format!("options-{theme}.png"));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A page with a tag of its own at the lower left corner and two rows, beside a shape.
fn page_session() -> Session {
    let page = PageBuilder::new().name("Page-1").cell_u("PageWidth", "11", "IN").cell_u("PageHeight", "8.5", "IN");
    let page = page_tags::tag(page, "First", "Tavrin", ("2", "3"), ("2", "0"), "2");
    let page = page_tags::action(page, "Count", Some("Tavrin"), "SETF(\"User.count\",1)");
    let page = page_tags::action(page, "Wider page", Some("Tavrin"), "SETF(\"PageWidth\",PageWidth*1.25)");
    let doc = DocBuilder::new().page(1, page).build();
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    session
}

#[test]
fn a_pages_tag_and_its_menu_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("ACTION_TAG_SHOTS").map(std::path::PathBuf::from);
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(page_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_at_with(app, [1100.0, 700.0], 1.5, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let button = w.state().element("action_tag.page.First").expect("the button is drawn").rect;
        shot(&w, &textures, shots.as_ref(), &format!("page-button-{theme}.png"));
        click(&mut w, button.center());
        w.rest();
        assert!(w.state().element("menu.ShapeAction.Count").is_some());
        shot(&w, &textures, shots.as_ref(), &format!("page-menu-{theme}.png"));
        assert_eq!(w.state().ui_panics(), 0);
    }
}
