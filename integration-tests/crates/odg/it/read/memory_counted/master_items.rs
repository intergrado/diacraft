//! Members of an instance whose data says what of them is the master's, what the markup made and they do not have, and where they stood. The lists are gone once a member has what they say: it pays for
//! its places among those that hold the master's sections.

use diacraft_odg::{Limits, read_partial};

use crate::ext::docfile_cost::file_of;
use crate::read::shapes::as_master::{FORMULA, Member, drawing, instance, master, member, section, stamp_of};
use crate::support::drawing::Drawing;

/// `n` members that say of `sections` sections that they are the master's, with `more` in the data of each.
fn members(n: usize, sections: u32, more: &str) -> Drawing {
    let all: String = (0..sections).map(|ix| section(ix, FORMULA)).collect();
    let file = file_of(&(master(&all) + &instance(1)));
    let tokens = (0..sections).map(|ix| format!("c.{ix}")).collect::<Vec<_>>().join(" ");
    let item = format!("1 m.{} z=1,0.75 {tokens}", stamp_of(&file));
    drawing(&(0..n).map(|k| Member { x: (k % 1000) as f64 / 100.0, more: more.to_owned(), ..member(item.clone()) }).collect::<Vec<_>>(), &file)
}

/// Members that hold thirty sections of their master.
pub(super) fn with_sections(n: usize) -> Drawing {
    members(n, 30, "")
}

/// Members with the lists that a save writes for each.
pub(super) fn with_lists(n: usize) -> Drawing {
    let units = r#" diacraft:units="IN BottomMargin=- LeftMargin=- LineWeight=- RightMargin=- TopMargin=-" diacraft:gone="s.Connection._""#;
    members(n, 1, &format!(r#"{units} diacraft:member-positions="1 5e-1 3.75e-1 - - - -" diacraft:fp-c-LineCap="ac0e40e7f71b9c66""#))
}

fn read(drawing: &Drawing) -> (u64, u64) {
    let (read, report) = read_partial(&drawing.bytes(), &Limits::default());
    let doc = read.unwrap();
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let outline = |shape: &diacraft_doc::Shape| shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    (report.index.read_cost().items, group.children.iter().map(|shape| outline(shape) as u64).sum())
}

/// A place is one item. What the data says of a section was one more, and its text.
#[test]
fn what_the_data_says_of_the_masters_sections_is_not_paid_for_once_it_is_settled() {
    let each = |sections: u32| {
        let (few, many) = (read(&members(20, sections, "")), read(&members(60, sections, "")));
        assert_eq!(many.1 - few.1, 40 * u64::from(sections), "the members have the master's outline");
        (many.0 - few.0) / 40
    };
    let more = each(101) - each(1);
    assert!(more < 150, "{more} items for a hundred sections more");
}

/// A word of a list is one item while the data is read, and nothing after it but the text on the style.
#[test]
fn a_list_in_the_data_is_not_paid_for_once_it_is_settled() {
    let each = |more: &str| (read(&members(60, 1, more)).0 - read(&members(20, 1, more)).0) / 40;
    let bare = each("");
    for (list, word) in [("gone", "c.User_"), ("units", "User_=-")] {
        let words = (0..100).map(|at| word.replace('_', &at.to_string())).collect::<Vec<_>>().join(" ");
        let more = each(&format!(r#" diacraft:{list}="{words}""#)) - bare;
        let text = (words.len() as u64).div_ceil(56);
        assert!(more < 2 * text + 50, "{more} items for a hundred words of {list}, whose text is {text}");
    }
}
