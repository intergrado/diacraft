use super::{Marks, list_style_markup};
use crate::read::values::units::LenUnit;
use crate::write::markup::emit::Pfx;
use crate::write::paragraphs::runs::ListSpec;

/// Each attribute of the level that the markup writes is added to the count that the save charges: the two widths, the size for each script type and the face.
#[test]
fn each_attribute_of_the_level_is_counted() {
    let pfx = Pfx { draw: "d".into(), svg: "s".into(), fo: "f".into(), style: "st".into(), text: "t".into(), declare: String::new(), scope: 0 };
    let spec = ListSpec { bullet: "\u{2022}".into(), symbol: false, font: None, size: None, gap: None, ind_left: None, ind_first: None };
    for (face, added) in [(None, 5), (Some("Symbol"), 6)] {
        let mut attributes = 3;
        let marks = Marks { name: "L1", bullet: "\u{2022}", face };
        let text = list_style_markup(&spec, &marks, &pfx, LenUnit::In, &mut attributes).unwrap();
        assert_eq!(attributes, 3 + added, "{text}");
        let level = text.split_once("<st:list-level-properties").unwrap().1;
        assert_eq!(level.matches("=\"").count() as u64, added, "{text}");
    }
}
