//! The file without what is DiaCraft's own, for a file that goes to somebody who should not see costs, notes or a password in a setting. The documentation, the names of the
//! resources and the roles stay, for they are part of the process.

use diacraft_bpmn::write::model::File;

use super::walk;

/// Takes away the rows of every element and page, the kind of each resource and the text on each edge.
pub(super) fn without_details(file: &mut File) {
    // The walk visits every element that holds rows, and nothing here can fail.
    let _ = walk::each(file, |element| {
        element.common.rows.clear();
        if let Some(rows) = element.page_rows {
            rows.clear();
        }
        Ok(())
    });
    for resource in &mut file.resources {
        resource.is_entity = false;
    }
    for page in &mut file.pages {
        for edge in &mut page.diagram.edges {
            edge.name = "".into();
        }
        for process in &mut page.processes {
            process.page_rows.clear();
        }
        if let Some(collaboration) = &mut page.collaboration {
            collaboration.page_rows.clear();
        }
    }
}
