use std::sync::Arc;

use super::*;
use crate::canvas::picture::PictureSource;
use crate::state::UiState;
use crate::state::drawings::Drawings;

const BOX: ViewDocument = ViewDocument::Master(1);
const RING: ViewDocument = ViewDocument::Master(2);

fn parked() -> ParkedView {
    ParkedView::opened_like(&UiState::default(), &Arc::new(PictureSource::system()))
}

/// The drawing's window 1, the window 2 of the master Box and then the drawing's second window, 3, at the back in this order.
fn set() -> (DrawingViews, Drawings) {
    let (mut views, mut window) = (DrawingViews::new(), Drawings::new(true));
    assert_eq!(views.add_master(BOX, parked(), || window.next_view()), Some(2));
    assert_eq!(views.add(parked(), || window.next_view()), Some(3));
    (views, window)
}

#[test]
fn a_document_is_named_as_the_list_of_documents_names_it() {
    assert_eq!(ViewDocument::Drawing.to_string(), "drawing");
    assert_eq!(ViewDocument::Master(12).to_string(), "master:12");
    assert_eq!(ViewDocument::of_master("master:12"), Some(ViewDocument::Master(12)));
    for id in ["drawing", "stencil:file-1", "master:", "master:-1", "master:4294967296", ""] {
        assert_eq!(ViewDocument::of_master(id), None, "{id}");
    }
}

#[test]
fn the_window_of_a_master_stands_last_and_is_counted_apart() {
    let (views, _) = set();
    assert_eq!(views.ids().collect::<Vec<_>>(), [1, 3, 2]);
    assert_eq!((views.count(), views.several(), views.first()), (2, true, Some(1)));
    assert_eq!([1, 3, 2].map(|id| views.document_of(id)), [ViewDocument::Drawing, ViewDocument::Drawing, BOX]);
    assert_eq!((views.window_of(BOX), views.window_of(RING)), (Some(2), None));
}

#[test]
fn eight_windows_of_the_drawing_fit_beside_that_of_a_master() {
    let (mut views, mut window) = set();
    for expected in 4..=9 {
        assert_eq!(views.add(parked(), || window.next_view()), Some(expected));
    }
    assert_eq!(views.add(parked(), || window.next_view()), None, "a ninth of the drawing");
    assert!(views.add_master(RING, parked(), || window.next_view()).is_some(), "but another master");
}

/// The window that comes to the front as one closes is of the same document, whatever was in front between them.
#[test]
fn the_window_behind_is_of_the_same_document() {
    let (mut views, _) = set();
    views.stack = vec![3, 2, 1];
    assert_eq!(views.behind(), Some(3));
    views.stack = vec![3, 1, 2];
    assert_eq!(views.behind(), None, "a master has one window");
}

/// A document that did not change keeps the revision it was drawn at, whatever the session's is by now. The one in front follows the session, as its picture does.
#[test]
fn an_unchanged_document_keeps_the_revision_it_was_drawn_at() {
    let mut app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None);
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    let master = app.session.document().unwrap().masters.iter().next().unwrap().id;
    app.note_documents();
    app.execute("master.edit", &json!({"master": master})).unwrap();
    app.note_documents();
    let of_the_drawing = |app: &mut DiacraftApp| app.in_view(1, |app| app.revision_on_view()).unwrap();
    let drawn = of_the_drawing(&mut app);
    app.execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[0.1, 0.1], [0.4, 0.4]]})).unwrap();
    app.note_documents();
    assert_eq!(of_the_drawing(&mut app), drawn, "an edit of the master is none of the drawing");
    assert_eq!(app.revision_on_view(), app.session.revision());
    let params = json!({"page": 1, "tool": "rectangle", "points": [[5.0, 5.0], [6.0, 6.0]]});
    app.execute("document.run", &json!({"document": "drawing", "command": "shape.draw", "params": params})).unwrap();
    app.note_documents();
    assert!(of_the_drawing(&mut app) > drawn);
    let pages = |app: &DiacraftApp| app.document_on_view().unwrap().pages.iter().map(|page| page.shapes.len()).collect::<Vec<_>>();
    assert_eq!((app.in_view(1, |app| pages(app)).unwrap(), pages(&app)), (vec![2], vec![2]), "each window reads its own document");
    assert!(app.ui.drawing_views.shows_the_active_document() && !app.in_view(1, |app| app.ui.drawing_views.shows_the_active_document()).unwrap());
}
