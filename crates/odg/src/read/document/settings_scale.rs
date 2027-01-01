//! The scale a drawing says in its settings: `ScaleNumerator` and `ScaleDenominator` of `ooo:configuration-settings`.
//!
//! **The lengths of a file are changed by the scale found here, and the pages hold it** (`crate::paper`): a scale that one of the two missed would leave the drawing in lengths that no scale explains.

use diacraft_container::xml::El;

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units;

/// The set of items that holds the two.
const SET: &str = "ooo:configuration-settings";

/// The most bytes the text of an item may have and be a number. LibreOffice writes an `int`, 11 characters at the most, and a double written in full takes under 1,100. A longer text is no number,
/// and is not looked through.
pub(crate) const MOST_NUMBER_BYTES: usize = 4096;

/// A step of the walk of the settings.
enum Step<'t> {
    /// To an element, and whether it is in the set.
    Enter(&'t El, bool),
    /// Out of an element that declared so many prefixes.
    Leave(usize),
}

/// The first number of each item, that on paper before that of the drawing.
type Items = [Option<f64>; 2];

/// The scale in `settings.xml`, when both items are there.
pub(crate) fn scale(r: &mut Reader, tree: &El) -> Result<Option<(f64, f64)>, OdgError> {
    let mut names = Names::default();
    let mark = names.enter(tree);
    if !names.is(tree, Ns::Office, "document-settings") {
        return Err(OdgError::UnexpectedRoot { part: "settings.xml" });
    }
    let found = items_of(&mut names, tree, |attrs| saw(r, attrs));
    names.leave(mark);
    Ok(told(r, found, "settings.xml"))
}

/// The scale in the `office:settings` of a flat drawing, which are its `settings.xml`. The caller is in the element.
pub(crate) fn scale_in<'t>(r: &mut Reader, names: &mut Names<'t>, settings: &'t El) -> Option<(f64, f64)> {
    r.saw_element();
    r.saw_attrs(names.attrs(settings).len());
    let found = items_of(names, settings, |attrs| saw(r, attrs));
    told(r, found, "office:settings")
}

/// The scale in the tree of a `settings.xml`, for what changes the lengths of the file.
pub(crate) fn scale_of(tree: &El) -> Option<(f64, f64)> {
    let mut names = Names::default();
    names.enter(tree);
    if names.is(tree, Ns::Office, "document-settings") { both(items_of(&mut names, tree, |_| ())) } else { None }
}

fn saw(r: &mut Reader, attrs: usize) {
    r.saw_element();
    r.saw_attrs(attrs);
}

/// The items that the elements in `holder` give. The item sets nest (a map of view entries); the walk keeps its own stack, in document order (children pushed last first, so that the first item of a
/// name is the one read), and reads only the set named for the configuration. **Each element may declare the prefixes it uses**, so the walk goes in and out of each. `saw` is given the number of
/// attributes of each element.
fn items_of<'t>(names: &mut Names<'t>, holder: &'t El, mut saw: impl FnMut(usize)) -> Items {
    let mut found: Items = [None, None];
    let mut stack: Vec<Step<'t>> = Vec::new();
    let push = |stack: &mut Vec<Step<'t>>, el: &'t El, inside: bool| {
        let first = stack.len();
        stack.extend(el.elements().map(|child| Step::Enter(child, inside)));
        if let Some(children) = stack.get_mut(first..) {
            children.reverse();
        }
    };
    push(&mut stack, holder, false);
    while let Some(step) = stack.pop() {
        let (el, inside) = match step {
            Step::Enter(el, inside) => (el, inside),
            Step::Leave(declared) => {
                names.leave(declared);
                continue;
            }
        };
        stack.push(Step::Leave(names.enter(el)));
        let (ns, local) = names.element(el);
        let attrs = names.attrs(el);
        saw(attrs.len());
        let name = attrs.peek(Ns::Config, "name");
        if ns == Ns::Config && local == "config-item" && inside {
            let item = match name {
                Some("ScaleNumerator") => found.first_mut(),
                Some("ScaleDenominator") => found.last_mut(),
                _ => None,
            };
            if let Some(item) = item.filter(|item| item.is_none()) {
                *item = number_of(&el.text());
            }
            continue;
        }
        push(&mut stack, el, inside || (ns == Ns::Config && local == "config-item-set" && name == Some(SET)));
    }
    found
}

/// The number that the text of an item is, the blanks around it aside: none for a text of more than [`MOST_NUMBER_BYTES`].
pub(crate) fn number_of(text: &str) -> Option<f64> {
    if text.len() > MOST_NUMBER_BYTES {
        return None;
    }
    units::number_any(text.trim())
}

/// The scale of two numbers above 0.
fn both([paper, drawing]: Items) -> Option<(f64, f64)> {
    paper.zip(drawing).filter(|(paper, drawing)| *paper > 0.0 && *drawing > 0.0)
}

/// [`both`], with a warning for items that are there and give no scale.
fn told(r: &mut Reader, found: Items, part: &str) -> Option<(f64, f64)> {
    let scale = both(found);
    if scale.is_none() && found.iter().any(Option::is_some) {
        r.warn("scale_unreadable", || format!("the drawing scale in {part} cannot be read; 1 to 1 is used"));
    }
    scale
}
