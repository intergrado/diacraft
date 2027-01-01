use diacraft_doc::{CellAddr, CellName, Links, Media, Sheet};

use super::*;
use crate::draw::{Clipboard, PasteRoute, Placement, copy_shapes, drop_shape, paste_shapes, pictures};

const CHAIN: u32 = 100;

/// Styles 1 to `CHAIN`, each based on the one before it, with a `USE()` in the last when `use_name` is given.
fn chained(use_name: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    for id in 1..=CHAIN {
        let parent = if id == 1 { 0 } else { id - 1 };
        let mut sheet = Sheet { links: Links { line: Some(parent), fill: Some(parent), text: Some(parent) }, ..Sheet::default() };
        if id == CHAIN
            && let Some(name) = use_name
        {
            sheet.cells.insert(CellName::new("FillPattern"), Cell::with_formula(&format!("USE(\"{name}\")"), Some(Value::from_text("254"))));
        }
        doc.add_style(Style {
            id,
            name: Some(Arc::from(format!("Style {id}"))),
            name_u: Some(Arc::from(format!("Style {id}"))),
            sheet: Arc::new(sheet),
            ..Style::default()
        })
        .unwrap();
    }
    doc
}

/// A shape of `id` that names the last of the chain of styles.
fn shaped(id: u32) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(Sheet { links: Links { line: Some(CHAIN), fill: Some(CHAIN), text: Some(CHAIN) }, ..Sheet::default() });
    Arc::new(shape)
}

#[test]
fn a_paste_of_many_shapes_looks_at_each_style_once() {
    let from = chained(None);
    let shapes: Vec<Arc<Shape>> = (1..=CHAIN).map(shaped).collect();
    let keys = MasterKeys::of(from.masters.iter());
    crate::tally::stencil::reset();
    let unfound = unfound_by_use(&keys, &from, &shapes).unwrap();
    let visits = crate::tally::stencil::styles_visited();
    assert!(unfound.is_empty());
    assert!(visits <= 3 * CHAIN as usize, "{visits} styles visited by a paste of {CHAIN} shapes");
}

#[test]
fn a_paste_finds_a_use_in_the_top_style_from_every_shape() {
    let mut from = chained(Some("Pattern"));
    from.add_master(Master { id: 7, name: Some(Arc::from("Pattern")), name_u: Some(Arc::from("Pattern")), ..Master::default() }).unwrap();
    let drawing = Document::new_blank();
    let keys = MasterKeys::of(drawing.masters.iter());
    for id in 1..=CHAIN {
        let shape = shaped(id);
        let unfound = unfound_by_use(&keys, &from, std::slice::from_ref(&shape)).unwrap();
        assert!(unfound.contains(&7), "shape {id}: {unfound:?}");
    }
}

/// The copy `ids` of page 1 of `source` is in another drawing.
fn carried(source: &Document, ids: &[u32]) -> Clipboard {
    let clip = copy_shapes(source, 1, ids).unwrap();
    Clipboard::from_fragment(&clip.to_fragment().unwrap(), &diacraft_native::fragment::limits()).unwrap()
}

/// A paste of shapes on many layers makes the layers the page lacks in one edit and reads the page's table a few times, whatever the number of layers: a table
/// read once for each layer is the square of the layers.
#[test]
fn a_paste_reads_the_pages_layer_table_a_fixed_number_of_times() {
    const LAYERS: u32 = 120;
    let mut source = Document::new_blank();
    let master = crate::stencil::find_master("rectangle").unwrap();
    let mut ids = Vec::new();
    for n in 0..LAYERS {
        let settings = layers::Settings { name: Some(format!("L{n}")), ..layers::Settings::default() };
        let ix = layers::add_layer(&mut source, 1, &settings).unwrap();
        let id = drop_shape(&mut source, 1, master, 1.0, 1.0).unwrap().id;
        layers::assign_layers(&mut source, 1, &[id], &[ix], layers::Mode::Replace, true).unwrap();
        ids.push(id);
    }
    let clip = carried(&source, &ids);
    let mut dest = Document::new_blank();
    let before = crate::tally::draw::tables_read();
    let pasted = paste_shapes(&mut dest, 1, &clip, Placement::Offset(0.0, 0.0), 0, PasteRoute::Paste).unwrap();
    let reads = crate::tally::draw::tables_read() - before;
    assert!(reads <= 4, "{reads} reads for {LAYERS} layers");
    assert_eq!(layers::read_layers(&dest, 1).unwrap().len(), LAYERS as usize);
    let last = dest.page(1).unwrap().shapes.get(pasted.ids.len() - 1).unwrap().sheet.lookup(&CellAddr::direct("LayerMember"));
    assert!(matches!(last, diacraft_doc::Lookup::Found(c) if c.value.as_ref().is_some_and(|v| v.text() == (LAYERS - 1).to_string())));
}

/// Pictures of one length are told apart by a hash of their bytes, not compared each with each.
#[test]
fn many_pictures_of_one_length_are_not_compared_each_with_each() {
    const PICTURES: u32 = 300;
    let drawing = |shade: u8| {
        let mut doc = Document::new_blank();
        for n in 0..PICTURES {
            let mut bytes = vec![shade; 2_000];
            bytes[..4].copy_from_slice(&n.to_le_bytes());
            let media = Arc::new(Media { part: Arc::from(format!("media/p{n}.bin")), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) });
            let shape = crate::stencil::picture_shape(n + 1, (1.0, 1.0), (1.0, 1.0), "Bitmap", media);
            let page = crate::draw::page_mut(&mut doc, 1).unwrap();
            page.push_shape(Arc::new(shape));
        }
        doc
    };
    let source = drawing(1);
    let clip = carried(&source, &(1..=PICTURES).collect::<Vec<_>>());
    let mut dest = drawing(2);
    crate::tally::draw::reset();
    paste_shapes(&mut dest, 1, &clip, Placement::Offset(0.0, 0.0), 0, PasteRoute::Paste).unwrap();
    let compared = crate::tally::draw::pictures_compared();
    assert!(compared <= PICTURES as usize, "{compared} comparisons of {PICTURES} pictures with {PICTURES}");
    assert_eq!(pictures::distinct(&dest).unwrap().len(), 2 * PICTURES as usize);
}

/// A master of the drawing's own that a paste puts back keeps what each picture says of its file: an object that shows a picture is found by its relationship. A master of
/// another file loses it.
#[test]
fn a_master_put_back_keeps_the_relationship_of_its_object_and_one_of_another_file_loses_it() {
    let media = Arc::new(Media { part: Arc::from("/m/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![5; 64]) });
    let mut shape = crate::stencil::picture_shape(5, (0.5, 0.5), (1.0, 1.0), "Object", media);
    let mut object = (**shape.foreign.as_ref().unwrap()).clone();
    object.rel_id = Some(Arc::from("rId7"));
    object.ext.make_mut().native.raw.push("kept", "yes");
    let object = Arc::new(object);
    shape.foreign = Some(Arc::clone(&object));
    shape.set_rel_source(Some("/m/master1.xml"));
    let shape = Arc::new(shape);
    let held =
        Arc::new(Master { id: 3, name_u: Some(Arc::from("Lamp")), shapes: ShapeList::from_vec(vec![Arc::clone(&shape)]), ..Master::default() });
    let from = Document::new_blank();
    let mut doc = Document::new_blank();
    let (map, _) = put_back(&mut doc, &from, &[], &[held]).unwrap();
    let back = Arc::clone(doc.master(map[&3]).unwrap().shapes.get(0).unwrap());
    let was = back.foreign.as_ref().unwrap();
    assert_eq!((&was.rel_id, &was.ext, &was.attrs), (&object.rel_id, &object.ext, &object.attrs), "the object is found by its relationship");
    assert_eq!(was.picture.as_ref().unwrap().bytes, object.picture.as_ref().unwrap().bytes);
    assert_eq!(back.rel_source(), Some("/m/master1.xml"));
    let cut = Pictures::of(&doc).unwrap().shape(&shape, FileTies::TakenOut, 0).unwrap();
    let foreign = cut.foreign.as_ref().unwrap();
    assert!(foreign.rel_id.is_none() && foreign.ext.get().is_none() && cut.rel_source().is_none(), "{foreign:?}");
}
