//! The pictures of the tiles that the styles of a save name, added to the package.

use diacraft_container::zip::Method;

use crate::WriteError;
use crate::package::Opened;
use crate::write::markup::scan::PartKind;
use crate::write::splice::package::archive::Changes;
use crate::write::splice::styles::markers::Def;
use crate::write::splice::styles::tiles::{picture, picture_name};
use crate::write::styling::fx::Fx;
use crate::write::{PartOut, WriteWork};

/// Adds the picture of each tile of DiaCraft's own that `styles.xml` names after the save and the package lacks, with its row of the manifest. A tile is named by a hash of its bytes, so
/// an entry of that name is the tile's, kept as it is.
pub(in crate::write) fn put_tile_pictures(
    opened: &Opened<'_>,
    outs: &[(PartKind, PartOut)],
    changes: &mut Changes,
    rows_new: &mut Vec<(String, String)>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    for (_, out) in outs.iter().filter(|(kind, _)| *kind == PartKind::Styles) {
        for def in &out.markers {
            let Def::Fx(Fx::Tile(tile)) = def else { continue };
            let name = picture_name(tile.hash);
            if opened.archive.position(&name).is_some() || changes.pictures.iter().any(|(n, ..)| *n == name) {
                continue;
            }
            let Some(bytes) = picture(tile.hash) else {
                return Err(WriteError::Unsupported("a fill image of DiaCraft's own whose picture the save was not given"));
            };
            work.hold((bytes.len() as u64).saturating_mul(2), "bytes of memory a save holds for the pictures it adds to a package")?;
            changes.pictures.push((name.clone(), bytes, Method::Deflated));
            // A manifest that lists the picture already (a damaged package: a row for a file it lacks) gets no second row, as a first thumbnail does.
            if opened.manifest.entry(&name).is_none() {
                rows_new.push((name, "image/png".to_owned()));
            }
        }
    }
    Ok(())
}
