use std::path::PathBuf;

use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, OD, Pkg, VsdxBuilder, shape, shape_with};
use egui::{Color32, Context};
use serde_json::json;

use super::super::{Art, parse};
use super::{MasterInfo, Scratch, picture_in};
use crate::DiacraftApp;

/// The content type of a stencil.
const CT_STENCIL: &str = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines

const RED: [u8; 3] = [200, 30, 30];

/// A folder of the test's own, taken away at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("diacraft-picture-tile-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A PNG of 2 by 2 pixels of one colour.
fn png([r, g, b]: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[r, g, b, 255].repeat(4)).unwrap();
    out
}

/// The pose cells of a box of 2 by 1 inches.
fn pose() -> String {
    [("PinX", "1"), ("PinY", "0.5"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5")]
        .iter()
        .map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#))
        .collect()
}

/// A stencil file of three masters: `Photo` shows a picture, `Lost` names one that the file lacks, and `Plain` is a box of lines.
fn stencil() -> Vec<u8> {
    let picture = r#"<Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#;
    let foreign = |id| shape_with(id, r#" Type="Foreign""#, &format!("{}{picture}", pose()));
    let lines = r#"<Cell N="LinePattern" V="1"/><Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row></Section>"#;
    let image = format!("{OD}image");
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(MasterSpec::new(1, "Photo").shapes(&foreign(5)).rel("rId1", &image, "../media/red.png"))
        .master(MasterSpec::new(2, "Lost").shapes(&foreign(5)).rel("rId1", &image, "../media/lost.png"))
        .master(MasterSpec::new(3, "Plain").shapes(&shape(5, &format!("{}{lines}", pose()))))
        .with(Pkg::new().part(&format!("{DIR}/media/red.png"), "image/png", png(RED)))
        .build()
}

/// A session with the stencil open, its id, and its masters in the order of the file.
fn opened(folder: &Folder) -> (Session, String, Vec<MasterInfo>) {
    let path = folder.0.join("photos.vssx");
    std::fs::write(&path, stencil()).unwrap();
    let mut session = Session::new();
    let id = session.execute("stencil.open", &json!({"path": path})).unwrap()["id"].as_str().unwrap().to_owned();
    let listed = parse(&session.execute("stencil.list", &json!({})).unwrap());
    let masters = listed.into_iter().find(|stencil| stencil.id == id).unwrap().masters;
    assert_eq!(masters.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Photo", "Lost", "Plain"]);
    (session, id, masters)
}

#[test]
fn the_picture_of_a_master_is_drawn_to_its_box_and_the_persons_drawing_is_not_touched() {
    let folder = Folder::new("drawn");
    let (session, id, masters) = opened(&folder);
    let image = Scratch::open_file(&id, &session).unwrap().picture(&masters[0]).unwrap();
    // The box is twice as wide as it is high.
    assert_eq!(image.size, [144, 72]);
    let [r, g, b] = RED;
    let near =
        |pixel: Color32| pixel.a() == 255 && [(pixel.r(), r), (pixel.g(), g), (pixel.b(), b)].iter().all(|(got, want)| got.abs_diff(*want) <= 8);
    for (x, y) in [(72, 36), (4, 4), (139, 67)] {
        let pixel = image.pixels[y * image.size[0] + x];
        assert!(near(pixel), "({x}, {y}) is {pixel:?}");
    }
    assert!(session.document().is_none());
    // A master that a drop refuses has no picture.
    let mut other = Session::new();
    assert!(other.adopt_file(&session, &id));
    assert!(picture_in(&mut other, &id, &masters[1]).is_none());
}

#[test]
fn a_tile_shows_the_picture_and_a_master_without_one_keeps_its_outline() {
    let folder = Folder::new("tile");
    let (session, _, masters) = opened(&folder);
    let mut app = DiacraftApp::new(session, None);
    let ctx = Context::default();
    let Art::Image(_, size) = app.art_of(&ctx, &masters[0]) else { panic!("the tile shows no picture") };
    assert_eq!(size, (144.0, 72.0));
    let opens = app.ui.stencils.scratch_opens;
    assert!(matches!(app.art_of(&ctx, &masters[0]), Art::Image(..)));
    assert_eq!(app.ui.stencils.scratch_opens, opens, "the picture is drawn once");
    assert!(!matches!(app.art_of(&ctx, &masters[1]), Art::Image(..)), "the file lacks the picture");
    assert!(matches!(app.art_of(&ctx, &masters[2]), Art::Outline(_)));
}
