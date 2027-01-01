//! Paste as Hyperlink and the Hyperlinks dialog in the window of a group: the link is one of the members selected, and with nothing selected one of the page
//! itself, which the window of the page then shows.

use super::*;
use crate::edit::clipboard::clipboard_shapes::{Shared, settle, window};
use crate::support::press;

const ADDRESS: &str = "https://example.org/a";

/// The window of a group of two squares, in front and with nothing selected, while the clipboard holds an address: the window, its id and the two members.
fn with_an_address() -> (Window, u64, [u32; 2]) {
    let mut s = landscape_session();
    let squares = [1.5, 3.5].map(|x| drawn(&mut s, "rectangle", [[x, 2.5], [x + 1.0, 3.5]], "#0000FF"));
    let group = id_of(&s.execute("shape.group", &json!({"ids": squares, "page": 1})).unwrap());
    let desk = Shared::default();
    desk.lock().unwrap().other_program_puts_text(ADDRESS);
    let mut w = window(s, 1, &desk, false);
    let view = command(&mut w, "window.openGroup", json!({"id": group, "page": 1}))["view"].as_u64().unwrap();
    (w, view, squares)
}

/// The addresses of the links of shape `id`, or of the page itself.
fn links(w: &mut Window, id: Option<u32>) -> Vec<String> {
    let listed = command(w, "hyperlink.list", json!({"id": id, "page": 1}));
    listed["links"].as_array().unwrap().iter().map(|link| link["address"].as_str().unwrap().to_owned()).collect()
}

fn paste_as_hyperlink(w: &mut Window) {
    run_command(w, "window.pasteAsHyperlink", json!({}));
    settle(w);
}

#[test]
fn a_pasted_link_goes_to_the_members_selected_and_the_window_stays() {
    let (mut w, view, squares) = with_an_address();
    run_command(&mut w, "edit.select", json!({"ids": squares}));
    let steps = undo_steps(&w);
    paste_as_hyperlink(&mut w);
    for id in squares {
        assert_eq!(links(&mut w, Some(id)), [ADDRESS], "member {id}: {:?}", w.state().notice());
    }
    assert!(links(&mut w, None).is_empty(), "the page gets none");
    assert_eq!((active(&w), w.state().selection(), undo_steps(&w)), (view, &squares[..], steps + 1), "one step, and both stay selected");
}

#[test]
fn a_link_pasted_with_nothing_selected_is_the_pages_own_and_the_window_of_the_page_comes_to_the_front() {
    let (mut w, view, squares) = with_an_address();
    let steps = undo_steps(&w);
    paste_as_hyperlink(&mut w);
    assert_eq!((front(&w)["document"].clone(), front(&w)["page"].clone()), (json!("drawing"), json!(1)));
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("The link was added to the page"), "{said}");
    assert_eq!((links(&mut w, None), undo_steps(&w), windows(&w).len()), (vec![ADDRESS.to_owned()], steps + 1, 2));
    assert!(squares.iter().all(|id| links(&mut w, Some(*id)).is_empty()), "no member gets it");
    // The Hyperlinks dialog works on the links of a member in the window of the group, and on those of the page in the window of the page.
    for (selected, document) in [(vec![squares[0]], "group"), (Vec::new(), "drawing")] {
        show(&mut w, view);
        run_command(&mut w, "edit.select", json!({"ids": selected}));
        run_command(&mut w, "window.hyperlinks", json!({}));
        assert_eq!(front(&w)["document"], "group", "the dialog opens where the person is");
        press(&mut w, "links.ok");
        w.rest();
        assert!(state(&w)["hyperlinks"].is_null(), "{}", state(&w)["hyperlinks"]);
        assert_eq!(front(&w)["document"], document, "{selected:?}");
    }
}
