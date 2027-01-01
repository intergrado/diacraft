//! The words a master's line bears alone, one for each thing that holds of the master.

use super::Master;

pub(super) fn master_word(m: &mut Master, word: &str) -> Result<(), String> {
    let flag = match word {
        "metric-kept" => &mut m.metric_kept,
        "hidden" => &mut m.hidden,
        "scaled" => &mut m.scaled,
        "connector" => &mut m.connector,
        "fixed-1d" => &mut m.fixed_1d,
        "part" => &mut m.part,
        "container" => &mut m.container,
        "structure" => &mut m.structure,
        "strip" => &mut m.strip,
        "group" => &mut m.group,
        "drops-us" => &mut m.drops_group_us,
        "drops-metric" => &mut m.drops_group_metric,
        "filled" => &mut m.filled,
        _ => return Err(format!("unknown field `{word}`")),
    };
    if std::mem::replace(flag, true) {
        return Err(format!("`{word}` is given twice"));
    }
    Ok(())
}
