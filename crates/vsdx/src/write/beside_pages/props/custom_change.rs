//! Whether a save has a new list of custom properties for `docProps/custom.xml`: the model's list beside the file's.

use diacraft_doc::{CustomProp, DocProps, Format, RawAttrs, is_program_property};

use super::{numbers, pid_of};
use crate::write::WriteError;

/// The VSDX custom properties `docProps/custom.xml` is to hold when they are not the file's (`base`'s), or `None` when the file's list stands.
///
/// **A model that came from a VSDX package lists what its file listed** (with a person's edits), so its list is written as it is, an empty one too: a person who took the last property away
/// has made it. **A model written as a new drawing** (one made here, read from an `.odg` or a `.diacraft` file: [`crate::write::from_model::held::written_new`]) cannot list the properties a writer gave its file of
/// its own accord ([`is_program_property`]), so those of them that the model does not name stay, and the model's own follow them, as the model lists them: a model with none is no change, a person's first
/// property added after the first save does not take the build number out, and a property renamed or taken away is so in the file. A property of the model whose number is taken is
/// numbered again ([`numbers`]); a file with no number left refuses the save in words.
pub(in crate::write) fn custom_to_write(base: &DocProps, doc: &diacraft_doc::Document) -> Result<Option<Vec<CustomProp>>, WriteError> {
    let vsdx = |p: &DocProps| -> Vec<CustomProp> { p.custom.iter().filter(|c| c.format == Format::Vsdx).cloned().collect() };
    if !crate::write::from_model::held::written_new(doc) {
        let (file, model) = (base.custom.iter().filter(|c| c.format == Format::Vsdx), doc.props.custom.iter().filter(|c| c.format == Format::Vsdx));
        return Ok((!file.eq(model)).then(|| vsdx(&doc.props)));
    }
    let (file, model) = (vsdx(base), vsdx(&doc.props));
    let own = |f: &&CustomProp| is_program_property(&f.name) && !model.iter().any(|m| m.name.eq_ignore_ascii_case(&f.name));
    let mut list: Vec<CustomProp> = file.iter().filter(own).cloned().collect();
    let kept: Vec<u32> = list.iter().filter_map(pid_of).collect();
    let wanted: Vec<Option<u32>> = model.iter().map(pid_of).collect();
    let numbers = numbers(&kept, &wanted).ok_or(WriteError::Limit("no number is left for a custom property"))?;
    for (mut prop, number) in model.into_iter().zip(numbers) {
        if let Some(number) = number.filter(|n| Some(*n) != pid_of(&prop)) {
            let pairs: Vec<(String, String)> =
                prop.raw.iter().map(|(k, v)| (k.to_owned(), if k == "pid" { number.to_string() } else { v.to_owned() })).collect();
            prop.raw = RawAttrs::from_pairs(pairs);
        }
        list.push(prop);
    }
    let held = list.len() == file.len() && list.iter().zip(&file).all(|(prop, in_file)| is_held_as(prop, in_file));
    Ok((!held).then_some(list))
}

/// Whether the file holds the model's property `prop` as `in_file`. A property that was read from a drawing of another format has no attributes
/// of the part: the writer gave the file's copy its `fmtid` and its `pid`, and they are no change. What the model does state is compared.
fn is_held_as(prop: &CustomProp, in_file: &CustomProp) -> bool {
    (&prop.name, &prop.value_type, &prop.value) == (&in_file.name, &in_file.value_type, &in_file.value)
        && prop.raw.iter().all(|(key, value)| in_file.raw.get(key) == Some(value))
        && in_file.raw.iter().all(|(key, _)| prop.raw.get(key).is_some() || matches!(key, "fmtid" | "pid"))
}
