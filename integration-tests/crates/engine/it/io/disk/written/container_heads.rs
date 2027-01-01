//! What a VSDX file says of the titles of our containers (`docs/commands/file.md`): the member that holds the title is the heading, and one edge of it faces what the container holds. Another
//! program that fits the container to its contents leaves the title its room. The rows are in the file and not in the drawing.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use serde_json::json;

use super::list_heads::{blank, drop_at, head, holders, in_the_file, number_of, row_of, saved};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The masters with a member for the title, and its place among the members.
const WITH_A_MEMBER: [(&str, usize); 8] = [
    ("ui-dialogs.dialog-form", 0),
    ("ui-dialogs.application-form", 0),
    ("ui-dialogs.notification-bubble", 0),
    ("wireframe-mobile-cards-and-containers.container", 0),
    ("wireframe-web-containers.container", 0),
    ("wireframe-web-containers.internet-browser", 1),
    ("uml-sequence.fragment", 1),
    ("data-legend.field-container", 1),
];

/// The masters that draw their title themselves, each with the lower edge of it in inches from the top.
const WITHOUT_A_MEMBER: [(&str, f64); 10] = [
    ("uml-component.component", 0.06 + 2.0 * 0.311_023_622),
    ("uml-deployment.component", 0.06 + 2.0 * 0.311_023_622),
    ("uml-deployment.component-instance", 0.06 + 2.0 * 0.311_023_622),
    ("uml-deployment.node", 0.125 + 0.277_952_756 + 0.311_023_622),
    ("uml-deployment.node-instance", 0.125 + 0.277_952_756 + 0.311_023_622),
    ("uml-class.package", 0.295_275_591),
    ("uml-component.package", 0.295_275_591),
    ("uml-deployment.package", 0.295_275_591),
    ("uml-usecase.subject", 0.295_275_591),
    ("uml-state.composite-state", 0.314_960_63),
];

/// The edge of the title that faces the inside, for the side of the container that the title is at.
const EDGES: [(&str, &str); 4] = [("top", "Bottom"), ("right", "Left"), ("bottom", "Top"), ("left", "Right")];

/// The place of the title among the members of the container `id` of a design.
fn title(d: &Document, id: u32) -> usize {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let count = d.shape(&at).unwrap().children.len();
    let part = |place: &usize| row_of(d, &at.child(u32::try_from(*place).unwrap()), "DiaCraftContainerPart");
    (0..count).find(|place| part(place) == "title").expect("a title")
}

#[test]
fn a_container_with_a_member_for_its_title_says_so() {
    let (dir, mut s) = (Dir::new(), blank());
    let made: Vec<(&str, usize, u32)> = WITH_A_MEMBER
        .into_iter()
        .zip(0..)
        .map(|((master, place), n)| (master, place, drop_at(&mut s, master, (5.0 + 10.0 * f64::from(n), 8.0))))
        .collect();
    let file = saved(&mut s, &dir, "containers.vsdx");
    for (master, place, id) in made {
        assert_eq!(head(&file, id, place), ["Heading", "Bottom"], "{master}");
    }
    assert_eq!(holders(doc(&s)), Vec::<String>::new(), "the drawing");
    assert!(holders(&file).iter().all(|at| at.starts_with('m')), "the masters say it for all: {:?}", holders(&file));
    assert_eq!(holders(doc(&opened(&dir.path("containers.vsdx")))), Vec::<String>::new(), "the file opened again");
}

#[test]
fn a_design_of_the_gallery_says_which_edge_of_its_title_faces_the_inside() {
    let (dir, mut s) = (Dir::new(), blank());
    let styles = run(&mut s, "container.styles", json!({}));
    let mut made = Vec::new();
    for (n, design) in (0..).zip(styles["designs"].as_array().unwrap()) {
        let at = json!({"page": 1, "style": design["id"], "heading": "Title", "x": 3.0 + 5.0 * f64::from(n % 5), "y": 3.0 + 5.0 * f64::from(n / 5)});
        made.push((id_of(&run(&mut s, "container.add", at)), design["heading"].as_str().unwrap().to_owned()));
    }
    // One of them on each side.
    for (n, (side, _)) in (0..).zip(EDGES) {
        let id = id_of(&run(
            &mut s,
            "container.add",
            json!({"page": 1, "style": styles["designs"][0]["id"], "heading": "Title", "x": 3.0 + 5.0 * f64::from(n), "y": 30.0}),
        ));
        run(&mut s, "container.heading", json!({"page": 1, "ids": [id], "side": side}));
        made.push((id, side.to_owned()));
    }
    let file = saved(&mut s, &dir, "designs.vsdx");
    for (id, side) in &made {
        let edge = EDGES.iter().find(|(at, _)| at == side).unwrap().1;
        assert_eq!(head(&file, *id, title(&file, *id)), ["Heading", edge], "container {id}, {side}");
    }
    assert_eq!(holders(&file).len(), made.len(), "the titles alone");
    assert_eq!(holders(doc(&s)), Vec::<String>::new(), "the drawing");
    let bytes = dir.read("designs.vsdx");
    let mut again = opened(&dir.path("designs.vsdx"));
    assert_eq!(holders(doc(&again)), Vec::<String>::new(), "the file opened again");
    run(&mut again, "file.save", json!({}));
    assert!(dir.read("designs.vsdx") == bytes, "a save with no edit");
}

/// The box of the last member of the container `id` of page 1, in inches from the left and the lower edge of the container: left, bottom, width and height, and the size of the container.
fn added(d: &Document, id: u32) -> ([f64; 4], (f64, f64)) {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let last = d.shape(&at).unwrap().children.len().checked_sub(1).expect("a member");
    assert_eq!(head(d, id, last)[0], "Heading", "{id}");
    let member = at.child(u32::try_from(last).unwrap());
    let number = |cell: &str| number_of(d, &member, cell);
    (
        [number("PinX") - number("LocPinX"), number("PinY") - number("LocPinY"), number("Width"), number("Height")],
        (number_of(d, &at, "Width"), number_of(d, &at, "Height")),
    )
}

fn assert_close(got: [f64; 4], want: [f64; 4], what: &str) {
    assert!(got.iter().zip(want).all(|(got, want)| (got - want).abs() < 1.0e-6), "{what}: {got:?} and not {want:?}");
}

/// Component and node: the box holds the line of the stereotype and the name below it, and follows when the stereotype is hidden.
#[test]
fn a_container_that_draws_its_title_itself_has_a_member_for_it_in_the_file() {
    let (dir, mut s) = (Dir::new(), blank());
    let made: Vec<(&str, f64, u32)> = WITHOUT_A_MEMBER
        .into_iter()
        .zip(0..)
        .map(|((master, low), n)| (master, low, drop_at(&mut s, master, (5.0 + 8.0 * f64::from(n % 5), 5.0 + 8.0 * f64::from(n / 5)))))
        .collect();
    let kinds = |d: &Document| {
        made.iter()
            .map(|(.., id)| d.shape(&d.find_shape(Owner::Page(1), *id).unwrap()).map(|shape| (shape.kind.clone(), shape.children.len())))
            .collect::<Vec<_>>()
    };
    let before = kinds(doc(&s));
    let file = saved(&mut s, &dir, "containers.vsdx");
    for (master, low, id) in &made {
        let (own, (wide, high)) = added(&file, *id);
        // A package's title stands on its box, in its tab; the titles of the others are inside theirs.
        let from = if master.ends_with(".package") { high } else { high - low };
        assert_close(own, [0.0, from, wide, *low], master);
    }
    assert_eq!(kinds(doc(&s)), before, "the drawing");
    let mut again = opened(&dir.path("containers.vsdx"));
    assert_eq!(kinds(doc(&again)), before, "the file opened again");
    let bytes = dir.read("containers.vsdx");
    run(&mut again, "file.save", json!({}));
    assert!(dir.read("containers.vsdx") == bytes, "a save with no edit");
    let component = made[0].2;
    run(&mut again, "sheet.set_cell", json!({"page": 1, "id": component, "cell": "User.Stereotype.Value", "formula": "FALSE"}));
    run(&mut again, "file.save", json!({}));
    let (own, (wide, high)) = added(&in_the_file(&dir, "containers.vsdx"), component);
    assert_close(own, [0.0, high - 0.371_023_622, wide, 0.371_023_622], "without the stereotype");
}

#[test]
fn a_container_of_the_gallery_has_a_member_for_its_title_in_the_file_on_each_side() {
    let (dir, mut s) = (Dir::new(), blank());
    let styles = run(&mut s, "container.styles", json!({}));
    let mut made = Vec::new();
    for (n, style) in (0..).zip(styles["styles"].as_array().unwrap()) {
        let at = json!({"page": 1, "style": style["id"], "heading": "Title", "x": 3.0 + 5.0 * f64::from(n % 5), "y": 3.0 + 5.0 * f64::from(n / 5)});
        made.push((id_of(&run(&mut s, "container.add", at)), "top"));
    }
    for (n, (side, _)) in (0..).zip(EDGES) {
        let id =
            id_of(&run(&mut s, "container.add", json!({"page": 1, "style": "strip", "heading": "Title", "x": 3.0 + 5.0 * f64::from(n), "y": 30.0})));
        run(&mut s, "container.heading", json!({"page": 1, "ids": [id], "side": side}));
        made.push((id, side));
    }
    let held = drop_at(&mut s, "rectangle", (3.0, 3.0));
    let parts = |d: &Document| d.page(1).unwrap().shapes.walk().count();
    let before = parts(doc(&s));
    let file = saved(&mut s, &dir, "gallery.vsdx");
    for (id, side) in &made {
        let (own, (wide, high)) = added(&file, *id);
        let want = match *side {
            "top" => [0.0, high - 0.3, wide, 0.3],
            "right" => [wide - 0.3, 0.0, 0.3, high],
            "bottom" => [0.0, 0.0, wide, 0.3],
            _ => [0.0, 0.0, 0.3, high],
        };
        assert_close(own, want, side);
        assert_eq!(head(&file, *id, 0)[1], EDGES.iter().find(|(at, _)| at == side).unwrap().1, "{side}");
    }
    assert_eq!((parts(doc(&s)), parts(&file)), (before, before + made.len()));
    let mut again = opened(&dir.path("gallery.vsdx"));
    assert_eq!(parts(doc(&again)), before, "the file opened again");
    let first = made[0].0;
    let info = |s: &mut Session| run(s, "container.info", json!({"page": 1, "ids": [first]}))["containers"][0]["members"].clone();
    assert_eq!(info(&mut again), json!([held]), "it holds the rectangle, and not the member");
    run(&mut again, "file.save_as", json!({ "path": dir.path("gallery.diacraft") }));
    let answer = run(&mut s, "drawing.compare", json!({ "other": dir.path("gallery.diacraft") }));
    assert_eq!(answer["same"], true, "{answer:#}");
}
