//! The pictures of a drawing's fill pattern masters that an `.odg` save hands to the writer: one for each master and pair of colors that a shape wears.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_NAME_BYTES};

/// The most pictures a save draws (the writer takes as many, `diacraft_odg::write::tiles::MOST_TILES`), and the most names it tries in vain before it
/// draws no more.
const MOST_PATTERN_TILES: usize = 256;

/// The most pixels a tile's picture has on its long side.
const TILE_PX: u32 = 256;

/// The pictures of a save and the shapes that wear each.
#[derive(Default)]
pub(crate) struct Tiles {
    pub tiles: Vec<diacraft_odg::PatternTile>,
    pub worn: Vec<diacraft_odg::PatternWorn>,
}

/// The pictures of the fill patterns that the drawing's shapes wear: each master and pair of colors drawn once by the renderer, and each shape named with the
/// picture that is its own, and with whether its pattern was edited since `before`, the drawing as the file has it. A master that cannot be drawn, and a pair past the most a save
/// draws, has none, and its fill keeps its cells in DiaCraft's data alone.
pub(crate) fn pattern_tiles(doc: &Document, before: Option<&Document>) -> Tiles {
    let mut out = Tiles::default();
    // A drawing with no fill pattern master has nothing to ask of its shapes.
    if !doc.masters.iter().any(|m| m.pattern_flags.is_some_and(|f| f & 4 != 0)) {
        return out;
    }
    let mut drawn: HashMap<(Arc<str>, diacraft_render::TileColours), String> = HashMap::new();
    // A name that gives no picture gives none in any colors, so it is tried once.
    let mut without: HashSet<Arc<str>> = HashSet::new();
    let mut edited: HashMap<Arc<str>, bool> = HashMap::new();
    for worn in diacraft_render::worn_fill_patterns(doc) {
        if worn.name.len() > MAX_NAME_BYTES || without.contains(&worn.name) {
            continue;
        }
        let key = (Arc::clone(&worn.name), worn.colours);
        let tile = match drawn.get(&key) {
            Some(known) => known.clone(),
            None if out.tiles.len() >= MOST_PATTERN_TILES || without.len() >= MOST_PATTERN_TILES => continue,
            None => {
                let Some(made) = draw(doc, &worn, out.tiles.len()) else {
                    without.insert(Arc::clone(&worn.name));
                    continue;
                };
                let name = made.name.clone();
                out.tiles.push(made);
                drawn.insert(key, name.clone());
                name
            }
        };
        let edited = *edited.entry(Arc::clone(&worn.name)).or_insert_with(|| before.is_some_and(|before| was_edited(&worn.name, before, doc)));
        out.worn.push(diacraft_odg::PatternWorn { page: worn.page, shape: worn.shape, tile, edited });
    }
    out
}

/// Whether the master that a `USE` of `name` finds is drawn otherwise in `now` than in `before`: another way to cover, another page or other shapes.
fn was_edited(name: &str, before: &Document, now: &Document) -> bool {
    match (before.master_by_use(name), now.master_by_use(name)) {
        (Some(was), Some(is)) => !Arc::ptr_eq(was, is) && (was.pattern_flags != is.pattern_flags || was.sheet != is.sheet || was.shapes != is.shapes),
        (was, is) => was.is_some() != is.is_some(),
    }
}

/// The picture of what `worn` wears, named by its place among the pictures.
fn draw(doc: &Document, worn: &diacraft_render::WornPattern, at: usize) -> Option<diacraft_odg::PatternTile> {
    crate::tally::io::pattern_tile_drawn();
    let picture = diacraft_render::fill_tile_picture(doc, &worn.name, TILE_PX, worn.colours)?;
    let repeat = match picture.repeat {
        diacraft_render::TileRepeat::Repeat => diacraft_odg::TileRepeat::Repeat,
        diacraft_render::TileRepeat::Centre => diacraft_odg::TileRepeat::Centre,
        diacraft_render::TileRepeat::Stretch => diacraft_odg::TileRepeat::Stretch,
    };
    Some(diacraft_odg::PatternTile {
        name: format!("pattern tile {at}"),
        png: Arc::from(picture.png),
        repeat,
        width: picture.width,
        height: picture.height,
        opacity: picture.opacity,
    })
}
